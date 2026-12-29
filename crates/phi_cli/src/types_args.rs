use std::path::PathBuf;

use crate::arguments::Arguments;
use crate::flag::Flag;

/// The arguments of `phi types [<project_dir>] [--check]`.
#[derive(Debug, PartialEq, Eq)]
pub struct TypesArgs {
    pub project: PathBuf,
    /// Compare the names file with the project, and write nothing.
    pub check: bool,
}

const CHECK: Flag = Flag::switch("--check");

impl TypesArgs {
    pub const FLAGS: &[Flag] = &[CHECK];

    pub fn parse(args: &Arguments) -> Result<Self, String> {
        Ok(Self {
            project: args.project()?.unwrap_or_else(|| PathBuf::from(".")),
            check: args.has(CHECK),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arguments::parser_of;

    fn parse(args: &[&str]) -> Result<TypesArgs, String> {
        let args = Arguments::read("types", TypesArgs::FLAGS, &mut parser_of(args))
            .map_err(|error| error.to_string())?;
        TypesArgs::parse(&args)
    }

    #[test]
    fn the_project_is_the_current_folder_by_default() {
        assert_eq!(
            parse(&["--check"]),
            Ok(TypesArgs {
                project: PathBuf::from("."),
                check: true,
            })
        );
        assert_eq!(
            parse(&["game"]),
            Ok(TypesArgs {
                project: PathBuf::from("game"),
                check: false,
            })
        );
    }

    #[test]
    fn phi_types_takes_one_folder_and_no_other_option() {
        assert!(parse(&["a", "b"]).is_err());
        assert!(parse(&["game", "--write"]).is_err());
    }
}
