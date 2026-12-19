# HinglishVoice MCP · v0.2.0

An AI client starts **hinglishvoice-mcp** over standard input/output. This lightweight process handles tool requests without loading the neural model. It starts **hinglishvoice speak** as a child for background synthesis. No listener, API key or browser tab is needed during agent use.

## Windows 11 setup

1. Extract the Windows package and keep both executables and all DLLs together in a permanent folder.
2. Open **hinglishvoice.exe** once. Download the 1.56 GB model if it is missing. Import a Voicebox ZIP or WAV you have permission to clone and name it **narrator**. Existing v0.1 profiles and weights are reused under the same Windows account. Close the studio after setup.
3. From the extracted folder, open PowerShell and run the following commands. The second prints a configuration for clients accepting mcpServers JSON.

```powershell
.\hinglishvoice-mcp.exe doctor
.\hinglishvoice-mcp.exe config
```

The doctor command checks file presence. Use `hinglishvoice.exe verify` for full model checksums. The worker checks them again before rendering.

### Codex CLI

Use the optional **Connect-Codex.cmd** in the Windows package or run the following in PowerShell with the Codex CLI on PATH. This registers a server named hinglishvoice. Check for an existing entry with that name first.

```powershell
$server = (Resolve-Path .\hinglishvoice-mcp.exe).Path
codex mcp add hinglishvoice -- $server
codex mcp list
```

Start a new session. To remove the registration, run `codex mcp remove hinglishvoice`. To use config.toml instead of the CLI, add one entry with your actual absolute path.

```toml
[mcp_servers.hinglishvoice]
command = 'C:\Tools\HinglishVoice\hinglishvoice-mcp.exe'
```

### Clients supporting local MCP over stdio

Merge the generated configuration into your client's existing settings. The example path must match the real file. A desktop client connects to the executable directly. Double-clicking the MCP executable alone just waits for messages.

```json
{
  "mcpServers": {
    "hinglishvoice": {
      "command": "C:\\Tools\\HinglishVoice\\hinglishvoice-mcp.exe"
    }
  }
}
```

### First request

> Use HinglishVoice to check setup, list my voices and preview “Har bite ke peeche ek code hai.” Render it with narrator. Poll until the WAV is verified. Tell me its duration and local path.

## Tools

| Tool | Input | Response |
|---|---|---|
| voice_doctor | none | Presence of engine, runtime, model files and voice count |
| list_voices | none | Imported profile names |
| preview_hinglish | text | Normalized reading and phrases |
| render_narration | text, voice, optional raw and style | Background job ID |
| narration_status | job_id | Stage or final WAV path, duration, sample rate |
| cancel_narration | job_id | Cancels active work and preserves completed files |

Tool results contain JSON in text content. For an edited reading, set raw to true. Style ranges from 0 to 1, with 0.5 as default. Preview is dictionary-based and may misread names or mixed-language text. Keep requests under 3,000 characters and 80 phrases. The model may still need shorter phrases. Render one job at a time per server, and poll every 5–10 seconds. Keep the session open until the job finishes. Closing stdin ends the server and cancels active work. The last 32 jobs are available during a session.

WAVs remain in the local data folder under renders/<job_id>/narration.wav. On Windows, open %LOCALAPPDATA%\HinglishVoice\renders. Scripts and progress logs are temporary and normally removed on status collection. A forced exit can leave files behind. A local path is useful only to a client with access to that machine. No audio is sent as a tool result. The connected AI can see scripts, profile names, status and output paths. Import and authorization stay in the local studio or CLI.

## Building and testing

Run `cargo build --release --locked` for both binaries. Place the ONNX Runtime library beside the engine or set ORT_DYLIB_PATH in the client environment, as described in README.md. Run `cargo test --locked` for offline protocol and CLI tests. The standalone adapter can be built with `cargo build --release --locked --bin hinglishvoice-mcp`. Keep it beside the engine for rendering. The Windows GNU build also requires the bundled libunwind.dll.

The adapter uses newline-framed JSON-RPC 2.0 over stdio. It supports initialization, ping, tool discovery and tool calls. It does not expose arbitrary shell commands, file-reading tools or a public HTTP endpoint. This is a local integration. There is no published npm or crates.io package.

References — [MCP lifecycle](https://modelcontextprotocol.io/specification/2025-11-25/basic/lifecycle), [Codex MCP setup](https://developers.openai.com/codex/mcp/), [Rust Blender MCP design reference](https://github.com/EL4CTEO/rust-blender-mcp). This adapter is independently implemented.
