// Lightweight stdio adapter. Only the sibling CLI ever loads ONNX Runtime.
#[path = "../text.rs"]
mod text;
use anyhow::{bail, ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    env, fs,
    io::{self, BufRead, Write},
    path::PathBuf,
    process::{Child, Command, Stdio},
};
const VERSION: &str = env!("CARGO_PKG_VERSION");

fn home() -> Result<PathBuf> {
    let dir = if let Some(p) = env::var_os("HINGLISHVOICE_HOME") {
        PathBuf::from(p)
    } else {
        PathBuf::from(
            env::var_os(if cfg!(windows) {
                "LOCALAPPDATA"
            } else {
                "HOME"
            })
            .context("Set HINGLISHVOICE_HOME")?,
        )
        .join("HinglishVoice")
    };
    Ok(std::path::absolute(dir)?)
}
fn engine() -> Result<PathBuf> {
    Ok(env::current_exe()?.with_file_name(format!("hinglishvoice{}", env::consts::EXE_SUFFIX)))
}
fn installed() -> Result<Vec<String>> {
    let folder = home()?.join("voices");
    let mut list = vec![];
    if folder.is_dir() {
        for e in fs::read_dir(folder)? {
            let e = e?;
            if !e.file_type()?.is_file() {
                continue;
            }
            let name = e.file_name();
            let Some(n) = name
                .to_str()
                .and_then(|s| s.strip_prefix("voice-"))
                .and_then(|s| s.strip_suffix(".wav"))
            else {
                continue;
            };
            if (1..=48).contains(&n.len())
                && n.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
            {
                list.push(n.to_string())
            }
        }
    }
    list.sort();
    Ok(list)
}
fn doctor() -> Result<Value> {
    let exe = engine()?;
    let lib = env::var_os("ORT_DYLIB_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            exe.with_file_name(format!(
                "{}onnxruntime{}",
                env::consts::DLL_PREFIX,
                env::consts::DLL_SUFFIX
            ))
        });
    let root = home()?;
    let missing: Vec<_> = include_str!("../../model.sha256")
        .lines()
        .filter_map(|s| s.split_once("  ").map(|p| p.1))
        .filter(|n| !root.join("model").join(n).is_file())
        .collect();
    let voices = installed()?;
    Ok(
        json!({"engine_found":exe.is_file(),"runtime_found":lib.is_file(),"missing_model_files":missing,"voice_count":voices.len(),"files_ready":exe.is_file()&&lib.is_file()&&missing.is_empty()&&!voices.is_empty(),"output_directory":root.join("renders"),"note":"Presence check only. Full model checksums are checked by the rendering worker."}),
    )
}
fn tools() -> Vec<Value> {
    let mut list = Vec::new();
    let mut add = |name: &str, desc: &str, props: Value, req: Value, read: bool| {
        list.push(json!({"name":name,"description":desc,"inputSchema":{"type":"object","properties":props,"required":req,"additionalProperties":false},"annotations":{"readOnlyHint":read,"destructiveHint":false,"openWorldHint":false}}));
    };
    let script = json!({"type":"string","minLength":1,"maxLength":3000});
    let job =
        json!({"job_id":{"type":"string","description":"Identifier returned by render_narration"}});
    add(
        "voice_doctor",
        "Check local runtime, model files and voice count without downloading anything.",
        json!({}),
        json!([]),
        true,
    );
    add(
        "list_voices",
        "List names of locally imported speaker profiles.",
        json!({}),
        json!([]),
        true,
    );
    add(
        "preview_hinglish",
        "Convert a Roman Hinglish script to an editable reading and list phrases.",
        json!({"text":script}),
        json!(["text"]),
        true,
    );
    add("render_narration","Start one local synthetic WAV job with an authorized profile. Poll narration_status every 5–10 seconds. Set raw=true for an edited reading.",json!({"voice":{"type":"string","pattern":"^[A-Za-z0-9_-]{1,48}$"},"text":script,"style":{"type":"number","minimum":0,"maximum":1,"default":0.5},"raw":{"type":"boolean","default":false}}),json!(["voice","text"]),false);
    add(
        "narration_status",
        "Get progress or a verified local WAV path, duration and sample rate.",
        job.clone(),
        json!(["job_id"]),
        true,
    );
    add(
        "cancel_narration",
        "Stop an in-progress render. Completed audio is preserved.",
        job,
        json!(["job_id"]),
        false,
    );
    list
}
struct Job {
    child: Child,
    id: String,
    dir: PathBuf,
    result: Option<Value>,
}
impl Job {
    fn start(mut args: Value) -> Result<Self> {
        let voices = installed()?;
        let voice = args["voice"].as_str().context("Missing voice")?;
        ensure!(
            voices.iter().any(|v| v == voice),
            "Unknown voice. Import an authorized reference through the studio first."
        );
        ensure!(
            doctor()?["files_ready"] == true,
            "Run voice_doctor and finish local setup first."
        );
        let raw = args
            .get("raw")
            .map(|v| v.as_bool().context("raw must be boolean"))
            .transpose()?
            .unwrap_or(false);
        let style = args
            .get("style")
            .map(|v| v.as_f64().context("style must be a number"))
            .transpose()?
            .unwrap_or(0.5);
        ensure!((0.0..=1.0).contains(&style), "style must be 0–1");
        let voice = voice.to_owned();
        let script = reading(&args["text"].take(), raw)?;
        let mut bytes = [0u8; 12];
        getrandom::fill(&mut bytes).map_err(|_| anyhow::anyhow!("Random ID unavailable"))?;
        let id = bytes.iter().map(|x| format!("{x:02x}")).collect::<String>();
        let folder = home()?.join("renders");
        fs::create_dir_all(&folder)?;
        let dir = folder.join(&id);
        fs::create_dir(&dir)?;
        let start = || -> Result<Child> {
            fs::write(dir.join("script.txt"), &script)?;
            let mut cmd = Command::new(engine()?);
            cmd.args([
                "speak",
                "--raw",
                "--voice",
                &voice,
                "--style",
                &style.to_string(),
                "--file",
            ])
            .arg(dir.join("script.txt"))
            .arg("--out")
            .arg(dir.join("narration.wav"));
            cmd.stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(fs::File::create_new(dir.join("progress.log"))?);
            Ok(cmd.spawn()?)
        };
        match start() {
            Ok(child) => Ok(Self {
                child,
                id,
                dir,
                result: None,
            }),
            Err(e) => {
                let _ = fs::remove_dir_all(dir);
                Err(e)
            }
        }
    }
    fn poll(&mut self, cancel: bool) -> Result<Value> {
        if let Some(v) = &self.result {
            return Ok(v.clone());
        }
        let status = self.child.try_wait()?;
        let log = fs::read_to_string(self.dir.join("progress.log")).unwrap_or_default();
        let stage = log.lines().last().unwrap_or("Checking model files");
        let mut result = if let Some(s) = status {
            if s.success() {
                match self.validate() {
                    Ok(v) => v,
                    Err(e) => json!({"state":"failed","reason":e.to_string()}),
                }
            } else {
                json!({"state":"failed","reason":log.chars().take(1500).collect::<String>()})
            }
        } else if cancel {
            self.child.kill()?;
            self.child.wait()?;
            json!({"state":"cancelled"})
        } else {
            return Ok(json!({"job_id":self.id,"state":"running","progress":stage}));
        };
        result["job_id"] = json!(self.id);
        self.result = Some(result.clone());
        let _ = fs::remove_file(self.dir.join("script.txt"));
        let _ = fs::remove_file(self.dir.join("progress.log"));
        if result["state"] != "completed" {
            let _ = fs::remove_file(self.dir.join("narration.wav"));
            let _ = fs::remove_dir(&self.dir);
        }
        Ok(result)
    }
    fn validate(&self) -> Result<Value> {
        let path = self.dir.join("narration.wav");
        let mut reader = hound::WavReader::open(&path)?;
        let s = reader.spec();
        ensure!(
            s.channels == 1
                && s.sample_rate == 24000
                && s.bits_per_sample == 16
                && reader.duration() > 0,
            "Invalid WAV format"
        );
        let mut peak = 0;
        for sample in reader.samples::<i16>() {
            peak = peak.max(sample?.unsigned_abs());
        }
        ensure!(peak > 0, "Silent WAV");
        Ok(
            json!({"state":"completed","synthetic":true,"path":path,"seconds":reader.duration() as f64/24000.,"sample_rate":24000}),
        )
    }
}
impl Drop for Job {
    fn drop(&mut self) {
        let _ = self.poll(true);
    }
}
fn reading(v: &Value, raw: bool) -> Result<String> {
    let s = v.as_str().context("text must be a string")?;
    ensure!(
        (1..=3000).contains(&s.chars().count()) && s.chars().any(char::is_alphanumeric),
        "Use 1–3000 characters with spoken content"
    );
    let out = if raw {
        s.to_owned()
    } else {
        text::normalize(s, None)?
    };
    text::split(&out)?;
    Ok(out)
}
fn call(name: &str, args: Value, jobs: &mut VecDeque<Job>) -> Result<Value> {
    let spec = tools()
        .into_iter()
        .find(|v| v["name"] == name)
        .context("Unknown tool")?;
    for key in args
        .as_object()
        .context("Expected an argument object")?
        .keys()
    {
        ensure!(
            spec["inputSchema"]["properties"].get(key).is_some(),
            "Unexpected argument {key}"
        );
    }
    match name {
        "voice_doctor" => doctor(),
        "list_voices" => Ok(json!({"voices":installed()?})),
        "preview_hinglish" => {
            let out = reading(&args["text"], false)?;
            Ok(json!({"reading":out,"phrases":text::split(&out)?}))
        }
        "render_narration" => {
            if let Some(last) = jobs.back_mut() {
                ensure!(
                    last.poll(false)?["state"] != "running",
                    "One job is already running. Poll or cancel it first."
                )
            }
            let job = Job::start(args)?;
            let result = json!({"job_id":job.id,"state":"running","poll_after_seconds":5});
            if jobs.len() >= 32 {
                jobs.pop_front();
            }
            jobs.push_back(job);
            Ok(result)
        }
        "narration_status" | "cancel_narration" => jobs
            .iter_mut()
            .find(|j| args["job_id"] == j.id)
            .context("Unknown job in this session")?
            .poll(name == "cancel_narration"),
        _ => bail!("Unknown tool"),
    }
}
fn rpc(msg: Value, jobs: &mut VecDeque<Job>, init: &mut bool) -> Option<Value> {
    let err = |code: i32, reason: &str| json!({"error":{"code":code,"message":reason}});
    let id = msg["id"].clone();
    if msg["jsonrpc"] != "2.0" || !msg["method"].is_string() {
        return Some(
            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32600,"message":"Invalid request"}}),
        );
    }
    msg.get("id")?;
    let p = &msg["params"];
    let mut reply = match msg["method"].as_str().unwrap() {
        "initialize" => {
            let ver = match p["protocolVersion"].as_str() {
                Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25")) => v,
                _ => "2025-11-25",
            };
            *init = true;
            json!({"result":{"protocolVersion":ver,"serverInfo":{"name":"hinglishvoice-mcp","version":VERSION},"capabilities":{"tools":{"listChanged":false}},"instructions":"Use an imported, authorized voice. Preview scripts before rendering. Poll background jobs until finished. Identify recordings as AI-generated."}})
        }
        "ping" => json!({"result":{}}),
        _ if !*init => err(-32002, "Initialize first"),
        "tools/list" => json!({"result":{"tools":tools()}}),
        "tools/call" => {
            let name = p["name"].as_str().unwrap_or("");
            if !tools().iter().any(|t| t["name"] == name) {
                err(-32602, "Unknown tool")
            } else {
                let args = p.get("arguments").cloned().unwrap_or(json!({}));
                let (value, failed) = match call(name, args, jobs) {
                    Ok(v) => (v, false),
                    Err(e) => (json!({"error":format!("{e:#}")}), true),
                };
                json!({"result":{"content":[{"type":"text","text":value.to_string()}],"isError":failed}})
            }
        }
        _ => err(-32601, "Method not found"),
    };
    reply["id"] = id;
    reply["jsonrpc"] = json!("2.0");
    Some(reply)
}
fn main() -> Result<()> {
    match env::args().nth(1).as_deref() {
        Some("doctor") => {
            println!("{}", serde_json::to_string_pretty(&doctor()?)?);
            return Ok(());
        }
        Some("config") => {
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &json!({"mcpServers":{"hinglishvoice":{"command":env::current_exe()?}}})
                )?
            );
            return Ok(());
        }
        None | Some("serve") => (),
        _ => bail!("Usage: hinglishvoice-mcp [serve | doctor | config]"),
    }
    let mut jobs = VecDeque::new();
    let mut init = false;
    let mut out = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str(&line) {
            Ok(msg) => rpc(msg, &mut jobs, &mut init),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(v) = reply {
            writeln!(out, "{v}")?;
            out.flush()?;
        }
    }
    Ok(())
}
