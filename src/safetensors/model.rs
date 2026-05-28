use std::path::PathBuf;

pub struct SafetensorsModel {
    pub model_path: PathBuf,
    pub config_path: PathBuf,
    pub tokenizer_path: PathBuf,
}
