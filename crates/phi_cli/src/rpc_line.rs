use std::path::{Path, PathBuf};

use lexopt::Parser;
use serde_json::{Map, Value};

use crate::arguments::{next_argument, text, Argument, Arguments, KnownFlags};
use crate::flag::Flag;
use crate::flag_error::FlagError;
use crate::rpc_flag::RpcFlag;
use crate::rpc_request_error::RpcRequestError;

const PROJECT: Flag = Flag::value("--project");

/// The arguments of `phi rpc`. `--project <dir>` can come before and after the command.
pub(crate) struct RpcLine {
    parser: Parser,
    project: Option<PathBuf>,
}

/// The arguments of one `phi rpc` command.
pub(crate) struct RpcArguments {
    values: Vec<String>,
    /// The field of each flag.
    fields: Map<String, Value>,
}

impl RpcArguments {
    pub(crate) fn values(&self) -> Vec<&str> {
        self.values.iter().map(String::as_str).collect()
    }

    /// The value of the field that `flag` sets.
    pub(crate) fn field(&self, flag: RpcFlag) -> Option<&Value> {
        self.fields.get(flag.field)
    }

    pub(crate) fn has_fields(&self) -> bool {
        !self.fields.is_empty()
    }

    /// The parameters of the call, which are the fields of the flags and `fields` of the values.
    pub(crate) fn params(mut self, fields: Value) -> Value {
        if let Value::Object(fields) = fields {
            self.fields.extend(fields);
        }
        Value::Object(self.fields)
    }
}

impl RpcLine {
    pub(crate) fn new(parser: Parser) -> Self {
        Self {
            parser,
            project: None,
        }
    }

    /// The folder of the game, which is the current folder with no `--project`.
    pub(crate) fn project(&self) -> &Path {
        self.project.as_deref().unwrap_or(Path::new("."))
    }

    /// Reads up to the name of the command. `None` when there is no command.
    pub(crate) fn command(&mut self) -> Result<Option<String>, RpcRequestError> {
        let known = KnownFlags {
            command: "rpc",
            own: &[PROJECT],
            shared: &[],
        };
        while let Some(argument) = next_argument(known, &mut self.parser)? {
            match argument {
                Argument::Value(command) => return Ok(Some(text(&command)?.to_owned())),
                Argument::Flag(_, None) => return Err(FlagError::NeedsValue(PROJECT.name).into()),
                Argument::Flag(_, Some(folder)) => self.set_project(folder.into())?,
            }
        }
        Ok(None)
    }

    /// Reads the arguments of `command`, which takes `flags`.
    pub(crate) fn read(
        &mut self,
        command: &str,
        flags: &[RpcFlag],
    ) -> Result<RpcArguments, RpcRequestError> {
        let own: Vec<Flag> = flags.iter().map(|flag| flag.flag).collect();
        let known = KnownFlags {
            command: &format!("rpc {command}"),
            own: &own,
            shared: &[PROJECT],
        };
        let args = Arguments::read_known(known, &mut self.parser).map_err(command_error)?;
        if let Some(folder) = args.value_of(PROJECT) {
            self.set_project(folder.into())?;
        }
        let mut fields = Map::new();
        for flag in flags.iter().filter(|flag| args.has(flag.flag)) {
            // Two flags such as --play and --stop set one field.
            let value = flag.json(args.text_of(flag.flag)?.unwrap_or_default())?;
            if fields.insert(flag.field.to_owned(), value).is_some() {
                return Err(RpcRequestError::InvalidArguments);
            }
        }
        let values = args
            .values
            .iter()
            .map(|value| text(value).map(str::to_owned))
            .collect::<Result<_, _>>()?;
        Ok(RpcArguments { values, fields })
    }

    /// The arguments that are not read yet, for the commands that still read words.
    pub(crate) fn rest(&mut self) -> Result<Vec<String>, FlagError> {
        let raw = self.parser.raw_args().expect("each flag has its value");
        raw.map(|argument| text(&argument).map(str::to_owned))
            .collect()
    }

    pub(crate) fn set_project(&mut self, folder: PathBuf) -> Result<(), FlagError> {
        match self.project.replace(folder) {
            Some(_) => Err(FlagError::Twice(PROJECT.name)),
            None => Ok(()),
        }
    }
}

/// A known flag that the user gives in a wrong way is a wrong argument of the command.
/// `--project` is not a flag of the command.
fn command_error(error: FlagError) -> RpcRequestError {
    match error {
        FlagError::NeedsValue(flag) | FlagError::Twice(flag) if flag != PROJECT.name => {
            RpcRequestError::CommandFlag(error)
        }
        _ => RpcRequestError::Flag(error),
    }
}
