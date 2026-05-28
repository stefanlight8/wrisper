use crate::whisper::{error::WhisperError, runtime::Runtime};
use candle_core::{DType, Device};

pub(crate) trait Loader {
    fn load(&self, dtype: DType, device: Device) -> Result<Runtime, WhisperError>;
}
