use phi_engine::storage::SaveNameError;

use crate::flag_error::FlagError;
use crate::rpc_args::RPC_COMMANDS;
use crate::unknown_command::unknown_name_line;

#[derive(Debug, thiserror::Error)]
pub enum RpcRequestError {
    #[error("invalid RPC command or argument")]
    InvalidArguments,
    #[error(transparent)]
    Flag(#[from] FlagError),
    #[error("invalid RPC command or argument: {0}")]
    CommandFlag(FlagError),
    #[error("{command} needs {needs}. It got {value}.")]
    WrongNumber {
        command: String,
        needs: &'static str,
        value: String,
    },
    #[error("invalid RPC command or argument: {0}")]
    ArgumentJson(phi_json::JsonError),
    #[error(
        "{flag} needs finite numbers with commas between them, such as {flag} 1,2 in 2D or {flag} 1,2,0 in 3D. It got \"{value}\"."
    )]
    Vector { flag: &'static str, value: String },
    #[error(transparent)]
    SaveName(#[from] SaveNameError),
    #[error("{}", unknown_name_line("rpc command", .0, RPC_COMMANDS))]
    UnknownCommand(String),
    #[error("give a graphics JSON object")]
    MissingGraphics,
    #[error("Invalid graphics JSON: {0}")]
    GraphicsJson(#[from] phi_json::JsonError),
    #[error("expected a graphics JSON object")]
    GraphicsObject,
}
