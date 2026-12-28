//! Microphone voice capture and Groq transcription.
//!
//! The caller passes the Groq key, model, and optional language.
//! Audio stays in memory and is dropped after encoding or transcription.

mod error;
mod voice;

pub use error::VoiceError;
pub use voice::{
    SpeechRequest, VoiceCapture, VoiceClip, VoiceOutcome, end_voice, list_input_devices,
    transcribe_clip, voice_to_text,
};
