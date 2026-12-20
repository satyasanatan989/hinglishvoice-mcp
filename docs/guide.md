# Installation and CLI guide

**[Connect your AI client](../MCP.md)** · Six local tools for setup checks, voice selection, script preview and background WAV rendering. The Rust stdio adapter and the speech engine ship as separate executables.

A small Rust studio and command-line tool for Hindi and Hinglish voiceovers. Import an authorized Voicebox export or a WAV, edit pronunciations, and render speech on your own CPU. Scripts and voice samples stay local. No Python, API key or cloud synthesis service is required.

## Windows quick start

1. Extract the **whole** Windows x64 archive to a writable folder. Keep the DLLs next to hinglishvoice.exe. The build is unsigned. Verify its origin before running it.
2. Open hinglishvoice.exe. Keep its terminal open. If the browser does not open, copy the full 127.0.0.1 link including the part after # into your browser. Keep this link private.
3. Click **Download model**. Allow roughly 1.56 GB of data and at least 2 GB of free space for setup. Progress is in the terminal. Only the initial download needs internet. If interrupted, start setup again. Verified files are reused.
4. Choose **Import a voice**. Select the original Voicebox ZIP without extracting it, or select a WAV. Name it narrator, confirm permission and click **Save voice locally**. Use a different name for each new profile.
5. Type a short line, select **Convert script**, then edit **Pronunciation**. Press **Generate narration**. Listen and download the WAV before closing the tab. Close the terminal to stop the server.

Start with one sentence. CPU rendering can take minutes. Do not expect real-time streaming. More expressive settings may affect speed and pronunciation. The output is synthetic. Label it as such when sharing.

### Example

Input — Aaj hum food science ka ek raaz decode karenge.

Editable reading — आज हम फ़ूड साइंस का एक राज़ डीकोड करेंगे।

Try Devanagari spellings for words the model mispronounces. The built-in dictionary covers common words and some food science terms. It cannot reliably classify every word. English “do”, “me”, and “main” are ambiguous. Put literal text between backticks to keep its spelling during conversion. Write complex numbers, dates, and units as spoken words. The number converter spells a subset of integers and otherwise reads digits individually. Long scripts split at punctuation or at a 100-character word boundary and may have audible changes between phrases.

## Command line for agents

From the extracted Windows folder, in PowerShell:

```powershell
.\hinglishvoice.exe setup
.\hinglishvoice.exe verify
.\hinglishvoice.exe import ".\my-profile.voicebox.zip" --name narrator --consent
.\hinglishvoice.exe preview "Aaj hum food science ko decode karenge."
.\hinglishvoice.exe speak --voice narrator --text "Aaj hum food science ko decode karenge." --out intro.wav
.\hinglishvoice.exe speak --voice narrator --file script.txt --out episode.wav --threads 4 --style 0.5
```

The CLI writes a JSON result to stdout for setup, verify, import and speak. Preview prints plain text. Progress and errors go to stderr. Failures have a nonzero exit code. Use a fresh output filename each time. Input files use UTF-8. Use --raw for already edited text. The optional --dict file overrides word pronunciations using the format in words.txt. Import supports --start and --seconds for selecting a clean clip of 3–12 seconds.

## Build from source

Install Rust 1.88 or later. Use a stable Rust toolchain, a C/C++ linker for your platform, and curl for model setup.

```sh
cargo test --locked
cargo build --release --locked
```

Download the matching CPU build of [Microsoft ONNX Runtime 1.22.1](https://github.com/microsoft/onnxruntime/releases/tag/v1.22.1) for your operating system. Put onnxruntime.dll next to the executable on Windows, or set ORT_DYLIB_PATH to the full path of the shared library. On Linux, use libonnxruntime.so.1.22.1. On macOS use the corresponding dylib. Linux example:

```sh
export ORT_DYLIB_PATH=/absolute/path/to/libonnxruntime.so.1.22.1
./target/release/hinglishvoice setup
./target/release/hinglishvoice studio
```

The Windows package includes the runtime DLLs. For missing MSVCP140 or VCRUNTIME140 libraries, install the [Microsoft Visual C++ x64 redistributable](https://aka.ms/vs/17/release/vc_redist.x64.exe). If the voice model fails validation, run setup again. If the model reaches the token limit, shorten the sentence. Close memory-heavy applications on low-RAM systems.

## Data and limitations

- Voicebox ZIP support expects exactly one WAV under samples/. Its transcript is not used. Select a single WAV manually for exports with several samples. Use clear, music-free speech. WAV input supports mono/stereo PCM or float, 8–192 kHz, up to 48 MiB. Studio uses the first 7.5 seconds or the shorter available clip. The output is 24 kHz, mono, 16-bit PCM.
- The profile is a short resampled recording, not a trained checkpoint. The model conditions on it at inference. Similarity, pronunciation, accent and pacing vary. There is no built-in perceptual watermark in this implementation.
- Data lives in %LOCALAPPDATA%\HinglishVoice on Windows or ~/HinglishVoice elsewhere. Set HINGLISHVOICE_HOME to a different private folder if needed. Remove a voice by deleting its WAV in voices/ while the app is closed. Remove model/ to free the model space. Temporary inputs and outputs may remain in the data folder after an abnormal exit.
- The browser server listens on 127.0.0.1 on a random port and processes one job at a time. For agent workflows use the separate local stdio MCP server or CLI. A browser-only chatbot cannot run it by cloning the repo.
- This version uses the Chatterbox Multilingual ONNX export, Hindi conditioning, a 4-bit language model, and full-size encoder and decoder graphs. The nine pinned files total 1,555,105,907 bytes. They are fetched separately and checked against model.sha256. The source ZIP does not contain weights, audio or a personal profile.
- The local synthesis path and Voicebox import were exercised on Linux x64. The Windows x64 executable was cross-compiled and has not been validated on a physical Windows machine. No GPU support or speed guarantee.

See [third-party notes](../THIRD_PARTY.md) for attribution. Only clone voices you own or have the speaker's explicit permission to use. Do not pass off synthetic speech as an authentic recording.
