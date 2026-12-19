# Local narration

Use the release binary or build with cargo build --locked --release. Read README.md for runtime setup. Ask before a first model download if the user has not authorized the 1.56 GB transfer. Confirm that the speaker authorized cloning before using import --consent. Keep personal references and generated recordings outside Git. Do not send voice data to a remote service.

Use preview to check Roman Hinglish conversion, correct the reading, then use speak --raw --voice NAME --file script.txt --out NEW.wav. Pass each argument separately and use UTF-8. Check the exit status, parse stdout as JSON for speak, and verify the WAV. Identify the output as synthetic. For code changes run cargo fmt --check and cargo test --locked.

When MCP is connected, use voice_doctor, list_voices and preview_hinglish before render_narration. Poll narration_status until completed. Report the verified path and duration. Cancel active work with cancel_narration if requested. See MCP.md.
