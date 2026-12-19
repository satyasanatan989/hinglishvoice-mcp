mod engine;
mod setup;
mod studio;
mod text;
mod voice;
use anyhow::{ensure, Context, Result};
use clap::{Parser, Subcommand};
use serde_json::json;
use std::{fs, path::PathBuf};
#[derive(Parser)]
#[command(version, about = "HinglishVoice • local Hindi and Hinglish narration")]
struct Cli {
    #[command(subcommand)]
    command: Option<Action>,
}
#[derive(Subcommand)]
enum Action {
    /// Open a local-only browser studio
    Studio,
    /// Fetch and verify the nine model files (1.55 GB)
    Setup,
    /// Verify the local model without network access
    Verify,
    /// Save an authorized voice from a Voicebox ZIP or PCM WAV
    Import {
        file: PathBuf,
        #[arg(long, default_value = "narrator")]
        name: String,
        #[arg(long, default_value_t = 0.)]
        start: f64,
        #[arg(long, default_value_t = 7.5)]
        seconds: f64,
        #[arg(long)]
        consent: bool,
    },
    /// Print normalized text without loading a neural model
    Preview {
        text: String,
        #[arg(long)]
        dict: Option<PathBuf>,
    },
    /// Generate a new synthetic 24 kHz WAV
    Speak {
        #[arg(long, default_value = "narrator")]
        voice: String,
        #[arg(long, conflicts_with = "file", required_unless_present = "file")]
        text: Option<String>,
        #[arg(long)]
        file: Option<PathBuf>,
        #[arg(long)]
        dict: Option<PathBuf>,
        #[arg(long, default_value = "narration.wav")]
        out: PathBuf,
        #[arg(long, default_value_t = 4)]
        threads: usize,
        #[arg(long, default_value_t = 0.5)]
        style: f32,
        #[arg(long)]
        raw: bool,
    },
}
fn profile(name: &str) -> Result<PathBuf> {
    ensure!(
        (1..=48).contains(&name.len())
            && name
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_'),
        "Use letters, digits, dash or underscore for the voice name"
    );
    Ok(setup::root()?
        .join("voices")
        .join(format!("voice-{name}.wav")))
}
fn main() -> Result<()> {
    let cli = Cli::parse();
    let model = setup::root()?.join("model");
    let action = cli.command.unwrap_or(Action::Studio);
    match action {
        Action::Studio => return studio::serve(),
        Action::Setup | Action::Verify => {
            setup::check(&model, matches!(action, Action::Setup))?;
            println!("{}", json!({"model":"verified","directory":model}));
        }
        Action::Import {
            file,
            name,
            start,
            seconds,
            consent,
        } => {
            ensure!(consent,"Only import your voice or a voice you have explicit permission to clone. Confirm with --consent.");
            let dest = profile(&name)?;
            let pcm = voice::load(&file, start, seconds)?;
            fs::create_dir_all(dest.parent().unwrap())?;
            voice::save(&dest, &pcm)?;
            println!(
                "{}",
                json!({"voice":name,"path":dest,"seconds":pcm.len() as f64/24000.})
            );
        }
        Action::Preview { text, dict } => println!("{}", text::normalize(&text, dict.as_deref())?),
        Action::Speak {
            voice,
            text,
            file,
            dict,
            out,
            threads,
            style,
            raw,
        } => {
            ensure!(
                !out.exists()
                    && out
                        .extension()
                        .is_some_and(|s| s.eq_ignore_ascii_case("wav")),
                "Choose an unused .wav output path"
            );
            ensure!(
                (1..=32).contains(&threads) && (0.0..=1.0).contains(&style),
                "Use threads 1–32 and style 0–1"
            );
            let src = if let Some(f) = file {
                fs::read_to_string(f)?
            } else {
                text.context("Use --text or --file")?
            };
            let clean = if raw {
                src.trim_start_matches('\u{feff}').to_string()
            } else {
                text::normalize(&src, dict.as_deref())?
            };
            let parts = text::split(&clean)?;
            let reference =
                voice::load(&profile(&voice)?, 0., 12.).context("Import this voice first")?;
            setup::check(&model, false)?;
            setup::runtime()?;
            let audio = engine::synth(&model, reference, &parts, threads, style)?;
            voice::save(&out, &audio)?;
            println!(
                "{}",
                json!({"synthetic":true,"output":out,"sample_rate":24000,"seconds":audio.len() as f64/24000.,"phrases":parts.len()})
            );
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_profile() {
        assert!(profile("../escape").is_err());
        assert!(profile("").is_err());
    }
}
