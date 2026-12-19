# Third-party components

HinglishVoice is an independent project. It does not include model weights in its application or source archives.

- [Resemble AI Chatterbox](https://github.com/resemble-ai/chatterbox), MIT. The [ONNX Community multilingual export and inference documentation](https://huggingface.co/onnx-community/chatterbox-multilingual-ONNX/tree/452d3f434aa592098f1eedac9099f33642ab2da5) provided the tensor contract and decoding reference. Credit to Resemble AI, ONNX Community, Xenova and Vladislav Bronzov. Model license and use terms apply separately.
- [ONNX Runtime](https://github.com/microsoft/onnxruntime/releases/tag/v1.22.1), Microsoft, MIT. Windows binary package includes Microsoft license and third-party notices under legal/.
- [LLVM-MinGW](https://github.com/mstorsjo/llvm-mingw) x64 toolchain and LLVM libunwind, Apache 2.0 with LLVM exceptions. Windows distribution includes LLVM license.
- Rust libraries including ort, tokenizers, tiny_http, clap, zip and hound are pinned in Cargo.lock. The Windows package includes dependency notices.
- Voicebox is a third-party export format. No affiliation or endorsement is implied.
