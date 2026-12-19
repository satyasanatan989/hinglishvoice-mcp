use crate::{profile, setup, text, voice};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{fs, io::Read, path::PathBuf, process::Command};
use tiny_http::{Header, Method, Request, Response, Server};

fn id() -> Result<String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|_| anyhow::anyhow!("OS randomness unavailable"))?;
    Ok(format!("{:032x}", u128::from_le_bytes(b)))
}
struct Temp(PathBuf);
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn status() -> Result<Value> {
    let root = setup::root()?;
    let mut voices = Vec::new();
    let dir = root.join("voices");
    if dir.exists() {
        for file in fs::read_dir(dir)? {
            let name = file?.file_name();
            if let Some(s) = name
                .to_str()
                .and_then(|s| s.strip_prefix("voice-"))
                .and_then(|s| s.strip_suffix(".wav"))
            {
                if profile(s).is_ok() {
                    voices.push(s.to_string())
                }
            }
        }
    }
    voices.sort();
    let ready = include_str!("../model.sha256").lines().all(|l| {
        root.join("model")
            .join(l.split_once("  ").unwrap().1)
            .is_file()
    });
    Ok(json!({"voices":voices,"ready":ready}))
}
fn handle(req: &mut Request) -> Result<(&'static str, Vec<u8>)> {
    let url = req.url().to_string();
    let is_voice = url.starts_with("/import/");
    let limit = if is_voice { 48 * 1024 * 1024 } else { 65536 };
    let mut body = Vec::new();
    req.as_reader().take(limit + 1).read_to_end(&mut body)?;
    ensure!(body.len() <= limit as usize, "Request too large");
    let root = setup::root()?;
    let result = match url.as_str() {
        "/status" => status()?,
        "/setup" => {
            setup::check(&root.join("model"), true)?;
            status()?
        }
        "/preview" => json!({"text":text::normalize(std::str::from_utf8(&body)?,None)?}),
        "/render" => {
            let info: Value = serde_json::from_slice(&body)?;
            let name = info["name"].as_str().context("Select a voice")?;
            let src = info["text"].as_str().context("Missing script")?;
            ensure!(src.chars().any(char::is_alphanumeric), "Enter your script");
            let style = info["style"].as_f64().unwrap_or(0.5);
            let input = Temp(root.join(format!("{}.txt", id()?)));
            let output = Temp(root.join(format!("{}.wav", id()?)));
            fs::write(&input.0, src)?;
            let run = Command::new(std::env::current_exe()?)
                .args([
                    "speak",
                    "--raw",
                    "--voice",
                    name,
                    "--style",
                    &style.to_string(),
                    "--file",
                ])
                .arg(&input.0)
                .arg("--out")
                .arg(&output.0)
                .output()?;
            ensure!(
                run.status.success(),
                "Synthesis failed. {} Check the runtime and the selected voice.",
                String::from_utf8_lossy(&run.stderr)
            );
            return Ok(("audio/wav", fs::read(&output.0)?));
        }
        _ if is_voice => {
            let fields: Vec<_> = url.split('/').collect();
            ensure!(
                fields.len() == 5 && fields[4] == "consent" && matches!(fields[3], "zip" | "wav"),
                "Select an authorized ZIP or WAV"
            );
            let dest = profile(fields[2])?;
            ensure!(
                !dest.exists(),
                "This name already exists. Choose another one."
            );
            fs::create_dir_all(dest.parent().unwrap())?;
            let temp = Temp(root.join(format!("{}.{}", id()?, fields[3])));
            fs::write(&temp.0, body)?;
            let pcm = voice::load(&temp.0, 0., 7.5)?;
            voice::save(&dest, &pcm)?;
            status()?
        }
        _ => anyhow::bail!("Unknown request"),
    };
    Ok(("application/json", serde_json::to_vec(&result)?))
}
pub fn serve() -> Result<()> {
    let srv = Server::http("127.0.0.1:0").map_err(|e| anyhow::anyhow!("{e}"))?;
    let host = srv.server_addr().to_string();
    let origin = format!("http://{host}");
    let token = id()?;
    let url = format!("{origin}/#{token}");
    eprintln!("HinglishVoice studio. Keep this window open. Close it to stop.\n{url}");
    if std::env::var_os("HV_NO_OPEN").is_none() {
        #[cfg(windows)]
        let _ = Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", &url])
            .spawn();
        #[cfg(target_os = "macos")]
        let _ = Command::new("open").arg(&url).spawn();
        #[cfg(target_os = "linux")]
        let _ = Command::new("xdg-open").arg(&url).spawn();
    }
    for mut req in srv.incoming_requests() {
        let header = |key: &'static str| {
            req.headers()
                .iter()
                .find(|h| h.field.equiv(key))
                .map(|h| h.value.as_str())
                .unwrap_or("")
        };
        let (code, mime, body) = if header("Host") != host {
            (403, "text/plain", vec![])
        } else if req.method() == &Method::Get && req.url() == "/" {
            (
                200,
                "text/html; charset=utf-8",
                include_bytes!("../studio.html").to_vec(),
            )
        } else if req.method() != &Method::Post
            || header("Origin") != origin
            || header("X-Studio") != token
        {
            (403, "text/plain", vec![])
        } else {
            match handle(&mut req) {
                Ok((mime, b)) => (200, mime, b),
                Err(e) => (
                    400,
                    "text/plain; charset=utf-8",
                    format!("{e:#}").into_bytes(),
                ),
            }
        };
        let mut resp = Response::from_data(body).with_status_code(code);
        for (k,v) in [("Content-Type",mime),("Cache-Control","no-store"),("X-Frame-Options","DENY"),("Content-Security-Policy","default-src 'self'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; media-src blob:; connect-src 'self'; frame-ancestors 'none'")]{
 resp.add_header(Header::from_bytes(k,v).unwrap());
 }
        let _ = req.respond(resp);
    }
    Ok(())
}
