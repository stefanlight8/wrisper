use std::{error, fmt};

#[derive(Debug)]
pub enum Error {
    LoadFailed(candle_core::Error),
}

impl error::Error for Error {}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::LoadFailed(err) => write!(f, "failed to load model: {:?}", err),
        }
    }
}
