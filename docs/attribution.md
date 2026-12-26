# Source and model inventory

No project license has been selected. See the respective upstream notices before redistributing any binaries, bundled resources or models. No weights, engine sources or third-party executables are committed.

| Component | Pin and source | Notes |
|---|---|---|
| PSCat | [0.8.0](https://github.com/PSCatLabs/pscat/tree/v0.8.0) | Code MIT or Apache-2.0. Crate metadata also identifies OFL-1.1, LPPL-1.3c and CC-BY-4.0 resources. |
| psanim | [0.3.0](https://github.com/PSCatLabs/psanim/tree/v0.3.0) | MIT or Apache-2.0. See Cargo.lock for the Rust graph. |
| Prior art | [Meta Muse and Jerome Banks, draft #605](https://github.com/PSCatLabs/psanim/pull/605) | Emotion and speech metadata, seeded movement and replay. New drawings and independent implementation. |
| Flite and built-in voices | [v2.2, e9e2e37](https://github.com/festvox/flite/blob/e9e2e37c329dbe98bfeb27a1828ef9a71fa84f88/COPYING) | CMU Language Technologies Institute, BSD-like terms and per-file notices. See target/flite/COPYING and lang/cmu_us_{slt,rms,awb,kal16}. Only procedural demo outputs appear in gallery. |
| whisper.cpp | [v1.7.6, a8d002c](https://github.com/ggml-org/whisper.cpp/tree/a8d002cfd879315632a579e73f0148d06959de36) | MIT. CPU build, Metal off. |
| Whisper tiny.en | [OpenAI Whisper](https://github.com/openai/whisper#license), [GGML conversion](https://huggingface.co/ggerganov/whisper.cpp/blob/main/ggml-tiny.en.bin) | MIT upstream weights, English, 77,704,715 bytes. SHA-256 921e4cf8686fdd993dcd081a5da5b6c365bfde1162e72b08d75ac75289920b1f. |
| Optional Whisper base.en | [GGML conversion](https://huggingface.co/ggerganov/whisper.cpp/blob/5359861c739e955e79d9a303bcbc70fb988958b1/ggml-base.en.bin) | MIT upstream weights. SHA-256 a03779c86df3323075f5e796cb2ce5029f00ec8869eee3fdfb897afe36c6d002. |
| Guide typefaces | [DM Sans](../site/fonts/DM-Sans-LICENSE.txt) and [Lilita One](../site/fonts/Lilita-One-LICENSE.txt) | Latin WOFF2 files via Fontsource, SIL Open Font License 1.1. Notices ship alongside the font files. |
| llama.cpp | [b6000 macOS arm64](https://github.com/ggml-org/llama.cpp/releases/tag/b6000) | MIT. Zip SHA-256 31dae7dd02b57cf96291742b79c8ac5dd1be88e70835e8a57a2556f35e7f87a0. On Linux, the ubuntu-x64 zip from the same release, SHA-256 66244356dd242ae3a2510929ec4a840db65a3f9e7ad712918dbf02a266badfa5. |
| Linux window | [egui and eframe 0.38](https://github.com/emilk/egui), [cpal 0.18](https://github.com/RustAudio/cpal) | MIT or Apache-2.0, and Apache-2.0. egui embeds fonts under their own licenses. See Cargo.lock for the full graph. Not used by the Mac app. |
| Qwen2.5-0.5B-Instruct | [GGUF revision 9217f5d](https://huggingface.co/Qwen/Qwen2.5-0.5B-Instruct-GGUF/tree/9217f5db79a29953eb74d5343926648285ec7e67) | Apache-2.0. Q4_K_M, 491,400,032 bytes. SHA-256 74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db. |
| System tools | Apple AppKit, CoreGraphics, AVFoundation, curl and external FFmpeg | Supplied separately. FFmpeg terms depend on configuration. No redistribution of these tools. |

scripts/setup.sh, scripts/whisper-base.sh and scripts/local-model.sh enforce the download pins. The model server is optional. Review license notices and permission strings again before packaging or distributing a signed build.
