use candle_transformers::models::whisper;

pub(crate) enum Transformers {
    FullPrecision(whisper::model::Whisper),
    Quantized(whisper::quantized_model::Whisper),
}
