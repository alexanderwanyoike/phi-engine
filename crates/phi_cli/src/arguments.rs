use std::ffi::{OsStr, OsString};
use std::path::PathBuf;

use lexopt::{Arg, Parser};

use crate::flag::Flag;
use crate::flag_error::FlagError;
use crate::unknown_command::unknown_flag_line;

/// The flags that a command takes.
#[derive(Debug, Clone, Copy)]
pub struct KnownFlags<'a> {
    /// The command as the user types it after `phi`, such as `rpc state`.
    pub command: &'a str,
    pub own: &'a [Flag],
    /// The flags of the command group. A hint does not name them.
    pub shared: &'a [Flag],
}

/// One argument of a `phi` command.
#[derive(Debug, PartialEq, Eq)]
pub enum Argument {
    /// A flag with its value. A flag that takes a value has `None` when no value follows it.
    Flag(Flag, Option<OsString>),
    Value(OsString),
}

/// All arguments of a `phi` command after its name.
#[derive(Debug, Default)]
pub struct Arguments {
    pub values: Vec<OsString>,
    flags: Vec<(Flag, Option<OsString>)>,
}

impl Arguments {
    /// Reads the arguments of a command with no command group.
    pub fn read(command: &str, own: &[Flag], parser: &mut Parser) -> Result<Self, FlagError> {
        let known = KnownFlags {
            command,
            own,
            shared: &[],
        };
        Self::read_known(known, parser)
    }

    pub fn read_known(known: KnownFlags, parser: &mut Parser) -> Result<Self, FlagError> {
        let mut arguments = Self::default();
        // An unknown flag comes first in the errors, because a misspelt flag can also be the
        // cause of a value that is not there.
        let mut fault = None;
        while let Some(argument) = next_argument(known, parser)? {
            match argument {
                Argument::Value(value) => arguments.values.push(value),
                Argument::Flag(flag, value) => {
                    if arguments.has(flag) {
                        fault.get_or_insert(FlagError::Twice(flag.name));
                    } else if flag.takes_value && value.is_none() {
                        fault.get_or_insert(FlagError::NeedsValue(flag.name));
                    }
                    arguments.flags.push((flag, value));
                }
            }
        }
        fault.map_or(Ok(arguments), Err)
    }

    /// The project folder of a command that takes no other value.
    pub fn project(&self) -> Result<Option<PathBuf>, String> {
        match self.values.as_slice() {
            [] => Ok(None),
            [folder] => Ok(Some(PathBuf::from(folder))),
            _ => Err("give only one project folder".to_owned()),
        }
    }

    pub fn has(&self, flag: Flag) -> bool {
        self.flags.iter().any(|&(given, _)| given == flag)
    }

    pub fn value_of(&self, flag: Flag) -> Option<&OsStr> {
        self.flags
            .iter()
            .find(|&&(given, _)| given == flag)?
            .1
            .as_deref()
    }

    pub fn text_of(&self, flag: Flag) -> Result<Option<&str>, FlagError> {
        self.value_of(flag).map(text).transpose()
    }
}

/// The text of an argument that is not a path.
pub fn text(argument: &OsStr) -> Result<&str, FlagError> {
    argument
        .to_str()
        .ok_or_else(|| FlagError::NotText(argument.to_string_lossy().into_owned()))
}

/// Reads one argument, and refuses a flag that the command does not know with the nearest flag.
pub fn next_argument(
    known: KnownFlags,
    parser: &mut Parser,
) -> Result<Option<Argument>, FlagError> {
    let mut raw = parser
        .try_raw_args()
        .expect("next_argument takes the value of each flag");
    let Some(typed) = raw.peek().map(OsStr::to_os_string) else {
        return Ok(None);
    };
    // lexopt reads `-0.5` as the short flag `-0`. phi has no such flags, and negative numbers are
    // normal values.
    if !is_flag(&typed) {
        raw.next();
        return Ok(Some(Argument::Value(typed)));
    }
    if typed == "--" {
        return Err(FlagError::Separator);
    }
    let name = match parser.next() {
        Ok(Some(Arg::Long(name))) => format!("--{name}"),
        // phi has no short flags after a command, so the hint is for all of `-frames`.
        _ => typed.to_string_lossy().into_owned(),
    };
    let flags = known.own.iter().chain(known.shared);
    let Some(&flag) = flags.clone().find(|flag| flag.name == name) else {
        let own: Vec<&str> = known.own.iter().map(|flag| flag.name).collect();
        let line = unknown_flag_line(known.command, &name, &own);
        return Err(FlagError::Unknown(line));
    };
    let value = value_after(flag, parser)?;
    Ok(Some(Argument::Flag(flag, value)))
}

/// Takes the value of `flag`. A value flag that a flag follows has no value, but the value after
/// `=` can start with `-`.
fn value_after(flag: Flag, parser: &mut Parser) -> Result<Option<OsString>, FlagError> {
    let attached = parser.optional_value();
    if !flag.takes_value {
        return match attached {
            Some(_) => Err(FlagError::TakesNoValue(flag.name)),
            None => Ok(None),
        };
    }
    let value = attached.or_else(|| parser.try_raw_args()?.next_if(|next| !is_flag(next)));
    if value.as_ref().is_some_and(|value| value.is_empty()) {
        return Err(FlagError::NeedsValue(flag.name));
    }
    Ok(value)
}

fn is_flag(argument: &OsStr) -> bool {
    matches!(
        argument.as_encoded_bytes(),
        [b'-', b'-', ..] | [b'-', b'a'..=b'z' | b'A'..=b'Z', ..]
    )
}

/// The parser of `phi` for these arguments.
#[cfg(test)]
pub fn parser_of(args: &[&str]) -> Parser {
    Parser::from_args(args.iter().map(OsString::from).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests;
