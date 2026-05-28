use std::{
    error::Error,
    fmt::{Display, Formatter, Result},
    io,
};

#[derive(Debug)]
pub enum WhisperError {
    UnknownModelType,
    OpenConfigError(io::Error),
    ParseConfigError(serde_json::Error),
    MapModelError(candle_core::Error),
    TokenizerError(Box<dyn Error + Send + Sync>),
    LoadError(candle_core::Error),
}

impl Error for WhisperError {}

impl Display for WhisperError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            WhisperError::UnknownModelType => write!(f, "unknown model type"),
            WhisperError::OpenConfigError(err) => write!(f, "failed to open config: {}", err),
            WhisperError::ParseConfigError(err) => write!(f, "failed to parse config: {}", err),
            WhisperError::MapModelError(err) => write!(f, "failed to map model: {}", err),
            WhisperError::TokenizerError(err) => write!(f, "failed to create tokenizer: {}", err),
            WhisperError::LoadError(err) => write!(f, "failed to load model: {}", err),
        }
    }
}
