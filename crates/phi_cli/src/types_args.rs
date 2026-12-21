use std::path::PathBuf;

use crate::flags::{Flags, Word};

/// The arguments of `phi types [<project_dir>] [--check]`.
#[derive(Debug, PartialEq, Eq)]
pub struct TypesArgs {
    pub project: PathBuf,
    /// Compare the names file with the project, and write nothing.
    pub check: bool,
}

impl TypesArgs {
    pub const FLAGS: Flags = Flags {
        values: &[],
        switches: &["--check"],
    };

    pub fn parse(args: &[Word]) -> Result<Self, String> {
        let mut project = None;
        let mut check = false;
        for &word in args {
            match word {
                Word::Flag("--check") => check = true,
                Word::Flag(option) => return Err(format!("unknown option {option}")),
                Word::Attached(value) => {
                    return Err(format!("{value} follows a flag with no value"))
                }
                Word::Value(folder) => {
                    if project.replace(PathBuf::from(folder)).is_some() {
                        return Err("give only one project folder".to_owned());
                    }
                }
            }
        }
        Ok(Self {
            project: project.unwrap_or_else(|| PathBuf::from(".")),
            check,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flags::split_words;

    fn parse(args: &[&str]) -> Result<TypesArgs, String> {
        TypesArgs::parse(&split_words(args))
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
