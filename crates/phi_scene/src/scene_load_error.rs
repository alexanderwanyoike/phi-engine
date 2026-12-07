use thiserror::Error;

#[derive(Debug, Error)]
pub enum SceneLoadError {
    #[error("failed to parse scene JSON {path}: {source}")]
    Json {
        path: std::path::PathBuf,
        #[source]
        source: serde_json::Error,
    },
}
