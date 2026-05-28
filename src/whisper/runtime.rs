use candle_core::Device;
use tokenizers::Tokenizer;

use crate::whisper::transformers::Transformers;

pub(crate) struct Runtime {
    device: candle_core::Device,
    transformers: Transformers,
    tokenizer: Tokenizer,
}

impl Runtime {
    pub(crate) fn new(device: Device, transformers: Transformers, tokenizer: Tokenizer) -> Runtime {
        Runtime {
            device,
            transformers,
            tokenizer,
        }
    }
}
