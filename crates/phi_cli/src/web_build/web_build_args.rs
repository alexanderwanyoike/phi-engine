use std::path::PathBuf;

use crate::flags::{Flags, Word, Words};

/// The arguments of `phi build --web <project> --out <dir>`.
#[derive(Debug, PartialEq, Eq)]
pub struct WebBuildArgs {
    pub project: PathBuf,
    pub out: PathBuf,
}

impl WebBuildArgs {
    pub const FLAGS: Flags = Flags {
        values: &["--out"],
        switches: &["--web"],
    };

    pub fn parse(args: &[Word]) -> Result<Self, String> {
        let mut web = false;
        let mut project = None;
        let mut out = None;
        let mut rest = Words::new(args);
        while let Some(word) = rest.next() {
            match word {
                Word::Flag("--web") => web = true,
                Word::Flag("--out") => {
                    let dir = rest.value().ok_or("--out needs a folder")?;
                    if out.replace(PathBuf::from(dir)).is_some() {
                        return Err("give --out only one time".to_owned());
                    }
                }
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
        if !web {
            return Err("phi build makes only web builds now. Give --web".to_owned());
        }
        Ok(Self {
            project: project.ok_or("give the project folder")?,
            out: out.ok_or("give the output folder with --out")?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flags::split_words;

    fn parse(args: &[&str]) -> Result<WebBuildArgs, String> {
        WebBuildArgs::parse(&split_words(args))
    }

    #[test]
    fn the_options_can_come_in_any_order() {
        let expected = || WebBuildArgs {
            project: PathBuf::from("game"),
            out: PathBuf::from("dist"),
        };
        assert_eq!(parse(&["--web", "game", "--out", "dist"]), Ok(expected()));
        assert_eq!(parse(&["--out", "dist", "game", "--web"]), Ok(expected()));
    }

    #[test]
    fn a_build_needs_web_a_project_and_one_output_folder() {
        for args in [
            &["game", "--out", "dist"][..],
            &["--web", "--out", "dist"],
            &["--web", "game"],
            &["--web", "game", "--out"],
            &["--web", "game", "--out", "a", "--out", "b"],
            &["--web", "game", "other", "--out", "dist"],
            &["--web", "game", "--out", "dist", "--fast"],
        ] {
            assert!(parse(args).is_err(), "{args:?} gave no error");
        }
    }
}
