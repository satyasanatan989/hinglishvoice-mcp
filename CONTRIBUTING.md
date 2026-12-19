# Contributing to HinglishVoice

The easiest first contribution is a pronunciation fix. Reproduce the issue with `cargo run --locked -- preview "your phrase"`. Include a short invented example and the intended reading.

1. Edit the lexicon in words.txt. The first field contains comma-separated spellings followed by the spoken form. Check ambiguous English words before adding global replacements.
2. Add a regression test in src/text.rs. Cover both Hindi and English contexts if a spelling is ambiguous.
3. Run `cargo fmt --check` and `cargo test --locked`. The tests work without model weights.
4. Open a pull request with the before and after readings. For engine changes report the operating system, hardware, model version and how you tested it.

Do not upload personal recordings, profile ZIPs, API keys, generated impersonations, or private scripts to issues, commits or pull requests.
