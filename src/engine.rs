// Native implementation of the Chatterbox Multilingual ONNX model contract.
// See THIRD_PARTY.md for the graph revision, authors and inference reference.
use anyhow::{anyhow, ensure, Context, Result};
use ort::{
    session::Session,
    value::{DynValue, Tensor},
};
use std::path::Path;
use tokenizers::Tokenizer;

fn open(root: &Path, name: &str, threads: usize) -> Result<Session> {
    let path = root.join("onnx").join(format!("{name}.onnx"));
    Ok(Session::builder()?
        .with_intra_threads(threads)?
        .with_inter_threads(1)?
        .with_memory_pattern(false)?
        .commit_from_file(&path)
        .with_context(|| format!("Opening {}", path.display()))?)
}

fn generate(
    text: &str,
    tokenizer: &Tokenizer,
    cond: &[f32],
    embed: &mut Session,
    lm: &mut Session,
    style: f32,
) -> Result<Vec<i64>> {
    let text = text.replace('।', ".");
    let encoded = tokenizer
        .encode(format!("[hi]{text}"), true)
        .map_err(|e| anyhow!("{e}"))?;
    let mut ids: Vec<i64> = encoded.get_ids().iter().map(|&v| v as i64).collect();
    ensure!(
        ids.len() < 240,
        "Please split this sentence into shorter phrases"
    );
    let mut pos: Vec<i64> = ids
        .iter()
        .enumerate()
        .map(|(i, &x)| if x >= 6561 { 0 } else { i as i64 - 1 })
        .collect();
    let mut cache: Vec<(String, DynValue)> = Vec::new();
    for l in 0..30 {
        for kind in ["key", "value"] {
            cache.push((
                format!("past_key_values.{l}.{kind}"),
                Tensor::<f32>::new(&ort::memory::Allocator::default(), [1_i64, 16, 0, 64])?
                    .into_dyn(),
            ));
        }
    }
    let mut total = 0;
    let mut speech = Vec::new();
    let mut used = vec![false; 8194];
    used[6561] = true;
    for step in 0..400 {
        let e = embed.run(ort::inputs![
            Tensor::from_array(([1, ids.len()], ids))?,
            Tensor::from_array(([1, pos.len()], pos))?,
            Tensor::from_array(([1], vec![style]))?
        ])?;
        let (_, v) = e[0].try_extract_tensor::<f32>()?;
        let input = if step == 0 {
            [cond, v].concat()
        } else {
            v.to_vec()
        };
        let len = input.len() / 1024;
        total += len;
        cache.push((
            "inputs_embeds".into(),
            Tensor::from_array(([1, len, 1024], input))?.into_dyn(),
        ));
        cache.push((
            "attention_mask".into(),
            Tensor::from_array(([1, total], vec![1_i64; total]))?.into_dyn(),
        ));
        let output = lm.run(cache)?;
        let (_, scores) = output["logits"].try_extract_tensor::<f32>()?;
        let last = &scores[scores.len() - used.len()..];
        let (token, _) = last
            .iter()
            .enumerate()
            .map(|(id, &s)| {
                let score = if !used[id] {
                    s
                } else if s < 0.0 {
                    s * 1.2
                } else {
                    s / 1.2
                };
                (id, score)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        if token == 6562 {
            ensure!(!speech.is_empty(), "Model returned empty speech");
            return Ok(speech);
        }
        used[token] = true;
        speech.push(token as i64);
        ids = vec![token as i64];
        pos = vec![step + 1];
        cache = output
            .into_iter()
            .skip(1)
            .map(|(k, v)| (k.replacen("present.", "past_key_values.", 1), v))
            .collect();
    }
    anyhow::bail!("No stop token within 400 steps. Add punctuation or shorten the phrase.")
}

pub fn synth(
    root: &Path,
    reference: Vec<f32>,
    parts: &[String],
    threads: usize,
    style: f32,
) -> Result<Vec<f32>> {
    let tokenizer =
        Tokenizer::from_file(root.join("tokenizer.json")).map_err(|e| anyhow!("{e}"))?;
    eprintln!("Encoding reference locally...");
    let mut encoder = open(root, "speech_encoder", threads)?;
    let outputs = encoder.run(ort::inputs![Tensor::from_array((
        [1, reference.len()],
        reference
    ))?])?;
    let (_, cond) = outputs[0].try_extract_tensor::<f32>()?;
    let (_, prompt) = outputs[1].try_extract_tensor::<i64>()?;
    let (xs, x) = outputs[2].try_extract_tensor::<f32>()?;
    let (fs, f) = outputs[3].try_extract_tensor::<f32>()?;
    let (cond, prompt, speaker, features) = (
        cond.to_vec(),
        prompt.to_vec(),
        Tensor::from_array((xs.to_vec(), x.to_vec()))?,
        Tensor::from_array((fs.to_vec(), f.to_vec()))?,
    );
    drop(outputs);
    drop(encoder);
    let mut embed = open(root, "embed_tokens", threads)?;
    let mut lm = open(root, "language_model_q4", threads)?;
    let mut chunks = Vec::new();
    for (i, t) in parts.iter().enumerate() {
        eprintln!("Generating phrase {}/{}...", i + 1, parts.len());
        let mut tokens = prompt.clone();
        let generated = match generate(t, &tokenizer, &cond, &mut embed, &mut lm, style) {
            Err(e) if e.to_string().starts_with("No stop token") => {
                eprintln!("Retrying with a different expression...");
                let alternate = if style > 0.4 { 0.3 } else { 0.55 };
                generate(t, &tokenizer, &cond, &mut embed, &mut lm, alternate)?
            }
            other => other?,
        };
        tokens.extend(generated);
        chunks.push(tokens);
    }
    drop(lm);
    drop(embed);
    eprintln!("Decoding speech...");
    let mut decoder = open(root, "conditional_decoder", threads)?;
    let mut audio = Vec::new();
    for tokens in chunks {
        let out = decoder.run(ort::inputs! {
        "speech_tokens"=>Tensor::from_array(([1,tokens.len()],tokens))?,
        "speaker_embeddings"=>&speaker,
        "speaker_features"=>&features
        })?;
        let (_, pcm) = out[0].try_extract_tensor::<f32>()?;
        ensure!(
            !pcm.is_empty() && pcm.iter().all(|v| v.is_finite()),
            "Invalid audio"
        );
        if !audio.is_empty() {
            audio.extend(vec![0.0; 3600]);
        }
        audio.extend_from_slice(pcm);
    }
    Ok(audio)
}
