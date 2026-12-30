use app::config::ai::Ai;
use laravel::config::Env;

#[laravel::test]
fn ai_configuration_uses_foundation_defaults() {
    let config = Ai::from_env(&Env::from_iter([("AI_MODEL_DIR", "models")]));

    assert_eq!(config.model_dir, "models");
    assert_eq!(config.execution_provider, "CPUExecutionProvider");
    assert_eq!(config.max_concurrency, 1);
}

#[laravel::test]
fn ai_configuration_reads_environment() {
    let config = Ai::from_env(&Env::from_iter([
        ("AI_MODEL_DIR", "custom-models"),
        ("AI_ONNX_EXECUTION_PROVIDER", "CPUExecutionProvider"),
        ("AI_MAX_CONCURRENCY", "2"),
    ]));

    assert_eq!(config.model_dir, "custom-models");
    assert_eq!(config.execution_provider, "CPUExecutionProvider");
    assert_eq!(config.max_concurrency, 2);
}
