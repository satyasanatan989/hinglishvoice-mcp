use anyhow::{ensure, Context, Result};
use hound::{SampleFormat, WavReader, WavSpec, WavWriter};
use std::{
    fs::{self, File},
    io::{BufWriter, Cursor, Read},
    path::Path,
};
const MAX: u64 = 48 * 1024 * 1024;

pub fn load(path: &Path, offset: f64, seconds: f64) -> Result<Vec<f32>> {
    ensure!(
        offset.is_finite() && (0.0..=3600.0).contains(&offset) && (3.0..=12.0).contains(&seconds),
        "Select 3–12 s with a non-negative offset"
    );
    ensure!(fs::metadata(path)?.len() <= MAX, "Reference exceeds 48 MiB");
    let mut data = Vec::new();
    if path
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("zip"))
    {
        let mut zip = zip::ZipArchive::new(File::open(path)?)?;
        let names: Vec<_> = zip
            .file_names()
            .filter(|s| s.starts_with("samples/") && s.to_lowercase().ends_with(".wav"))
            .map(String::from)
            .collect();
        ensure!(names.len()==1,"Expected one samples/*.wav in the Voicebox ZIP. For multiple voices select a single WAV directly.");
        let wav = zip.by_name(&names[0])?;
        ensure!(wav.size() <= MAX, "Expanded WAV exceeds limit");
        wav.take(MAX + 1).read_to_end(&mut data)?;
        ensure!(data.len() as u64 <= MAX, "Expanded WAV exceeds limit");
    } else {
        data = fs::read(path)?;
    }
    let w = WavReader::new(Cursor::new(data)).context("Use a PCM WAV or Voicebox export")?;
    let spec = w.spec();
    let sr = spec.sample_rate as usize;
    ensure!(
        (8000..=192000).contains(&sr) && (1..=2).contains(&spec.channels),
        "Expected mono or stereo at 8–192 kHz"
    );
    let channels = spec.channels as usize;
    let start = (offset * sr as f64) as usize * channels;
    let n = (seconds * sr as f64) as usize * channels;
    let x: Vec<f32> = match spec.sample_format {
        SampleFormat::Float => w
            .into_samples::<f32>()
            .skip(start)
            .take(n)
            .collect::<Result<_, _>>()?,
        SampleFormat::Int => {
            let scale = 2f32.powi(spec.bits_per_sample as i32 - 1);
            w.into_samples::<i32>()
                .skip(start)
                .take(n)
                .map(|v| v.map(|a| a as f32 / scale))
                .collect::<Result<_, _>>()?
        }
    };
    let x: Vec<f32> = x
        .chunks_exact(channels)
        .map(|c| c.iter().sum::<f32>() / channels as f32)
        .collect();
    ensure!(
        x.len() >= 3 * sr && x.iter().all(|s| s.is_finite()) && x.iter().any(|s| s.abs() > 0.005),
        "Need at least 3 seconds of audible speech"
    );
    if sr == 24000 {
        return Ok(x);
    }
    // Windowed-sinc low-pass resampling for clean 24 kHz speaker prompts.
    let rate = sr as f64 / 24000.;
    let cutoff = 0.94 / rate.max(1.);
    let mut y = Vec::with_capacity(x.len() * 24000 / sr);
    for i in 0..x.len() * 24000 / sr {
        let t = i as f64 * rate;
        let mut sum = 0.;
        let mut weights = 0.;
        for j in (t as usize).saturating_sub(31)..(t as usize + 33).min(x.len()) {
            let d = t - j as f64;
            let a = std::f64::consts::PI * d;
            let w = if d.abs() < 1e-9 {
                cutoff
            } else {
                (a * cutoff).sin() / a
            } * (0.5 + 0.5 * (a / 32.).cos());
            sum += w * x[j] as f64;
            weights += w;
        }
        y.push((sum / weights) as f32);
    }
    Ok(y)
}
pub fn save(path: &Path, pcm: &[f32]) -> Result<()> {
    ensure!(
        path.extension()
            .is_some_and(|x| x.eq_ignore_ascii_case("wav")),
        "Output must end in .wav"
    );
    let peak = pcm.iter().map(|v| v.abs()).fold(0f32, f32::max);
    ensure!(peak > 0.0001, "Generated audio is silent");
    let gain = (0.94 / peak).min(3.);
    let mut w = WavWriter::new(
        BufWriter::new(
            File::create_new(path).context("Choose a new output file in an existing folder")?,
        ),
        WavSpec {
            channels: 1,
            sample_rate: 24000,
            bits_per_sample: 16,
            sample_format: SampleFormat::Int,
        },
    )?;
    for &s in pcm {
        w.write_sample((s * gain * 32767.).round() as i16)?;
    }
    w.finalize()?;
    Ok(())
}
