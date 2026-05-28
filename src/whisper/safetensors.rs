use std::fs::File;

use candle_core::Device;
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::model::Whisper;
use tokenizers::Tokenizer;

use crate::whisper::error::WhisperError;
use crate::whisper::transformers::Transformers;
use crate::{
    safetensors::model::SafetensorsModel,
    whisper::{loader::Loader, runtime::Runtime},
};

impl Loader for SafetensorsModel {
    fn load(&self, dtype: candle_core::DType, device: Device) -> Result<Runtime, WhisperError> {
        let var = unsafe {
            VarBuilder::from_mmaped_safetensors(&[self.model_path.clone()], dtype, &device)
                .map_err(WhisperError::MapModelError)?
        };
        let config = serde_json::from_reader(
            File::open(self.config_path.clone()).map_err(WhisperError::OpenConfigError)?,
        )
        .map_err(WhisperError::ParseConfigError)?;
        let model = Whisper::load(&var, config).map_err(WhisperError::LoadError)?;

        Ok(Runtime::new(
            device,
            Transformers::FullPrecision(model),
            Tokenizer::from_file(self.tokenizer_path.clone())
                .map_err(WhisperError::TokenizerError)?,
        ))
    }
}
