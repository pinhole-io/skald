//! Failures from microphone capture and Groq transcription.
//!
//! A variant names the failure. It does not carry an API key or audio samples.

/// One voice capture or transcription failure.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum VoiceError {
    /// The microphone thread did not start.
    #[error("microphone thread did not start")]
    MicStart,
    /// The microphone thread panicked.
    #[error("microphone thread stopped unexpectedly")]
    MicThread,
    /// The recording has no samples.
    #[error("microphone recording is empty")]
    MicEmpty,
    /// Groq has no API key.
    #[error("Groq API key is required")]
    GroqKey,
    /// The host has no default input.
    #[error("no default microphone input device")]
    MicNone,
    /// Listing input devices failed. The string is the host error.
    #[error("failed to list microphone input devices: {0}")]
    MicList(String),
    /// The named input device is missing.
    #[error("microphone input device not found: {0}")]
    MicMissing(String),
    /// Opening the input stream failed. The string is the host error.
    #[error("failed to open microphone input stream: {0}")]
    MicOpen(String),
    /// The input sample format is not supported.
    #[error("unsupported microphone sample format")]
    MicFormat,
    /// Starting the input stream failed. The string is the host error.
    #[error("failed to start microphone input stream: {0}")]
    MicStartDetail(String),
    /// The sample rate is zero.
    #[error("microphone sample rate is zero")]
    MicRate,
    /// WAV encoding failed.
    #[error("failed to encode WAV audio")]
    MicEncode,
    /// The Groq client could not be built.
    #[error("failed to build Groq HTTP client")]
    GroqClient,
    /// The Groq request did not complete.
    #[error("failed to reach Groq transcription endpoint")]
    GroqReach,
    /// Groq rejected the upload. The string is the HTTP status.
    #[error("Groq transcription failed with status {0}")]
    GroqFailed(String),
    /// The Groq body was not text.
    #[error("Groq response body was not readable text")]
    GroqUnreadable,
    /// The Groq body had no transcript.
    #[error("Groq response JSON did not match expected format")]
    GroqUnexpected,
}
