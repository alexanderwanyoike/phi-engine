#[derive(Debug, thiserror::Error)]
pub enum RpcRequestError {
    #[error("invalid RPC command or argument")]
    InvalidArguments,
    #[error("give a graphics JSON object")]
    MissingGraphics,
    #[error("Invalid graphics JSON: {0}")]
    GraphicsJson(#[from] serde_json::Error),
    #[error("expected a graphics JSON object")]
    GraphicsObject,
}
