//! Error types for the Opus decoder.

use std::fmt;

/// Errors that can occur during Ogg/Opus decoding.
#[derive(Debug)]
pub enum OpusError {
    /// Invalid Ogg stream structure
    InvalidOggStream(String),
    /// Invalid Opus header
    InvalidOpusHeader(String),
    /// Opus decoder error
    DecoderError(i32),
    /// I/O error
    IoError(String),
    /// Unsupported feature
    Unsupported(String),
}

impl fmt::Display for OpusError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpusError::InvalidOggStream(msg) => write!(f, "Invalid Ogg stream: {}", msg),
            OpusError::InvalidOpusHeader(msg) => write!(f, "Invalid Opus header: {}", msg),
            OpusError::DecoderError(code) => write!(f, "Opus decoder error: {}", code),
            OpusError::IoError(msg) => write!(f, "I/O error: {}", msg),
            OpusError::Unsupported(msg) => write!(f, "Unsupported: {}", msg),
        }
    }
}

impl std::error::Error for OpusError {}

impl From<ogg::OggReadError> for OpusError {
    fn from(err: ogg::OggReadError) -> Self {
        OpusError::InvalidOggStream(format!("{:?}", err))
    }
}

impl From<std::io::Error> for OpusError {
    fn from(err: std::io::Error) -> Self {
        OpusError::IoError(err.to_string())
    }
}

pub type Result<T> = std::result::Result<T, OpusError>;
