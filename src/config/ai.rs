use laravel::config::Section;

#[derive(Clone, Debug, Section)]
pub struct Ai {
    /// Directory containing ONNX model files, relative to the application root.
    #[env("AI_MODEL_DIR", default = "models")]
    pub model_dir: String,

    /// ONNX Runtime execution provider used by the future inference worker.
    #[env("AI_ONNX_EXECUTION_PROVIDER", default = "CPUExecutionProvider")]
    pub execution_provider: String,

    /// Maximum concurrent inference jobs.
    #[env("AI_MAX_CONCURRENCY", default = 1)]
    pub max_concurrency: usize,
}
