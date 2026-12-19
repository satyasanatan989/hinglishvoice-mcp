use anyhow::{ensure, Context, Result};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io,
    path::{Path, PathBuf},
    process::Command,
};
pub fn root() -> Result<PathBuf> {
    if let Some(p) = std::env::var_os("HINGLISHVOICE_HOME") {
        return Ok(p.into());
    }
    Ok(PathBuf::from(
        std::env::var_os(if cfg!(windows) {
            "LOCALAPPDATA"
        } else {
            "HOME"
        })
        .context("Set HINGLISHVOICE_HOME")?,
    )
    .join("HinglishVoice"))
}
fn valid(path: &Path, hash: &str) -> Result<bool> {
    if !path.exists() {
        return Ok(false);
    }
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    Ok(format!("{:x}", digest.finalize()) == hash)
}
pub fn check(model: &Path, download: bool) -> Result<()> {
    for row in include_str!("../model.sha256").lines() {
        let (hash, name) = row.split_once("  ").unwrap();
        let path = model.join(name);
        if valid(&path, hash)? {
            continue;
        }
        ensure!(
            download,
            "Missing or invalid {name}. Run hinglishvoice setup"
        );
        fs::create_dir_all(path.parent().unwrap())?;
        let temp = path.with_file_name(format!(
            "{}.part",
            path.file_name().unwrap().to_string_lossy()
        ));
        let url=format!("https://huggingface.co/onnx-community/chatterbox-multilingual-ONNX/resolve/452d3f434aa592098f1eedac9099f33642ab2da5/{name}");
        eprintln!("Downloading {name}");
        let status = Command::new(if cfg!(windows) { "curl.exe" } else { "curl" })
            .args([
                "-fL",
                "--retry",
                "3",
                "--connect-timeout",
                "30",
                "--progress-bar",
                "-o",
            ])
            .arg(&temp)
            .arg(url)
            .status()
            .context("curl is required for setup")?;
        ensure!(
            status.success() && valid(&temp, hash)?,
            "Download failed or checksum mismatch for {name}. Rerun setup."
        );
        if path.exists() {
            fs::remove_file(&path)?
        }
        fs::rename(temp, path)?;
    }
    Ok(())
}
pub fn runtime() -> Result<()> {
    let lib = if let Some(p) = std::env::var_os("ORT_DYLIB_PATH") {
        PathBuf::from(p)
    } else {
        std::env::current_exe()?.with_file_name(if cfg!(windows) {
            "onnxruntime.dll"
        } else if cfg!(target_os = "macos") {
            "libonnxruntime.dylib"
        } else {
            "libonnxruntime.so"
        })
    };
    ensure!(lib.is_file(),"ONNX Runtime 1.22.1 missing. Place its library beside the executable or set ORT_DYLIB_PATH.");
    ort::init_from(lib.to_string_lossy()).commit()?;
    Ok(())
}
