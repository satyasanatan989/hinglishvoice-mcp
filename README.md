# HinglishVoice MCP

**Type Hinglish. Check the pronunciation. Render a Hindi voiceover locally.**

A Rust voice studio and MCP server for creators who write Hindi in Roman letters. Use a browser, your terminal, or an AI client that supports local MCP tools.

[Windows x64 release](https://github.com/satyasanatan989/hinglishvoice-mcp/releases/latest) · [Connect Codex or another MCP client](MCP.md) · [Build from source](docs/guide.md#build-from-source) · [License](LICENSE)

| What you type | What the voice reads |
| --- | --- |
| Har bite ke peeche ek code hai. | हर बाइट के पीछे एक कोड है. |
| Aaj hum food science ka ek raaz decode karenge. | आज हम फ़ूड साइंस का एक राज़ डीकोड करेंगे. |

The reading is editable. Change one word, try a different spelling, or paste your own Devanagari script.

![Local narration studio showing Roman Hinglish and its editable Devanagari pronunciation](docs/studio.png)

## Try it on Windows

1. Extract the Windows x64 ZIP from [Releases](https://github.com/satyasanatan989/hinglishvoice-mcp/releases). Keep the executables and DLLs together.
2. Run `hinglishvoice.exe` and choose **Download model**. The first download is **1.56 GB**. After setup, speech synthesis runs on your CPU without an API key or a Python install.
3. **Import a voice** from a WAV or a Voicebox ZIP containing one WAV. Use your own voice or one you have explicit permission to clone.
4. Enter a short script, click **Convert script**, edit the pronunciation and choose **Generate narration**. Save the 24 kHz WAV.

The Windows build is unsigned and cross-compiled. The end-to-end synthesis tests ran on Linux x64. See the [setup guide](docs/guide.md) for prerequisites and troubleshooting.

## Ask an agent for a voiceover

After importing a profile called `narrator`, run this in PowerShell from the extracted directory with the Codex CLI installed.

```powershell
$server = (Resolve-Path .\hinglishvoice-mcp.exe).Path
codex mcp add hinglishvoice -- $server
```

Start a new session and try this prompt.

> Use HinglishVoice to preview “Har bite ke peeche ek code hai.” Generate it with narrator, wait for the job to finish, and give me the WAV path and duration.

| Task | MCP tools |
| --- | --- |
| Check the local installation and available voices | `voice_doctor`, `list_voices` |
| Check the reading before spending CPU time | `preview_hinglish` |
| Start a render, check progress or stop the job | `render_narration`, `narration_status`, `cancel_narration` |

The MCP server uses stdio. A separate Rust worker loads the speech model for each render. Closing the studio is fine. Keep the MCP session open until the job finishes. [Configuration and examples](MCP.md)

## Try the pronunciation preview without model weights

With a Rust toolchain installed, run these commands from the repository root.

```sh
cargo run --locked --release -- preview "Har bite ke peeche ek code hai."
cargo test --locked
```

## What to expect

- **Quality** depends on your reference clip. Use clean single-speaker audio without music. Accents, English words and names can drift. The pronunciation dictionary is rule-based.
- **Speed** depends on your CPU. A 3.46-second clip took about 85 seconds in one Linux test. This version is intended for offline narration.
- **Privacy** — Local synthesis keeps reference audio on your computer. An AI client can see the script, profile names and output paths. Never commit personal voice files. Label synthetic voiceovers when sharing.
- **Model** — [Chatterbox Multilingual ONNX](https://huggingface.co/onnx-community/chatterbox-multilingual-ONNX) with a quantized language model and separate encoder and decoder. Weights are fetched separately and verified. [Attribution](THIRD_PARTY.md)

## Help improve spoken Hinglish

Found a word that sounds wrong? [Report a pronunciation](https://github.com/satyasanatan989/hinglishvoice-mcp/issues/new?template=pronunciation.md) with a short, non-private example and your preferred Devanagari spelling. [Contributions](CONTRIBUTING.md) are welcome.
