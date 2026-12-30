# Skald

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Rust edition 2024](https://img.shields.io/badge/rust-edition%202024-orange.svg)](Cargo.toml)
[![Rust 1.100.1](https://img.shields.io/badge/rust-1.100.1-orange.svg)](Cargo.toml)

**Microphone voice capture and Groq speech transcription.**

`skald` opens an input device with `cpal`, mixes samples to mono, encodes a 16-bit WAV in memory, and sends that clip to Groq. It does not write audio files to disk.

Writing: [Voice audio from the microphone should never hit disk](https://blog.nyoung.dev/posts/voice-audio-should-never-hit-disk/)

## Contents

- [Requirements](#requirements)
- [Install](#install)
- [API](#api)
- [Linux packages](#linux-packages)
- [Limits](#limits)
- [Development](#development)
- [License](#license)

## Requirements

- Rust 1.100.1. `rust-toolchain.toml` pins the channel.
- A Groq API key for transcription (`GROQ_API_KEY` or passed by the caller).

## Install

There is no crates.io package. Add this repository as a dependency:

```toml
skald = { git = "https://github.com/pinhole-io/skald" }
```

## API

```rust
use skald::{SpeechRequest, VoiceCapture, voice_to_text};

let capture = VoiceCapture::start(None)?;
// ... record speech ...
let outcome = voice_to_text(
    capture,
    std::env::var("GROQ_API_KEY")?,
    SpeechRequest {
        model: String::from("whisper-large-v3-turbo"),
        language: None,
    },
)?;
println!("{}", outcome.text);
```

- `list_input_devices` returns available input device names.
- `VoiceCapture::start` starts recording on the named device or the default input.
- `end_voice` stops recording and returns an in-memory `VoiceClip`.
- `transcribe_clip` sends a `VoiceClip` to Groq.
- `voice_to_text` stops recording and transcribes the clip in one call.

## Linux packages

On Debian or Ubuntu, `cpal` needs ALSA headers:

```bash
sudo apt install libasound2-dev
```

## Limits

- Audio stays in memory and is dropped after encoding or transcription.
- Clips are capped at `12_000_000` mono samples so uploads stay under Groq's limit. `VoiceOutcome::truncated` reports when the cap is reached.
- Empty clips return `VoiceError::MicEmpty` without calling Groq.
- Errors never include the API key or sample values.

## Development

```bash
cargo fmt
cargo clippy --all-targets -- -D warnings
bash scripts/check-max-lines.sh
cargo test
```

## License

The license is [MIT](LICENSE).
