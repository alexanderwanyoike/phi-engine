use std::path::PathBuf;

use crate::flags::Flags;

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

    pub fn parse(args: &[String]) -> Result<Self, String> {
        let mut web = false;
        let mut project = None;
        let mut out = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--web" => web = true,
                "--out" => {
                    let dir = rest.next().ok_or("--out needs a folder")?;
                    if out.replace(PathBuf::from(dir)).is_some() {
                        return Err("give --out only one time".to_owned());
                    }
                }
                option if option.starts_with("--") => {
                    return Err(format!("unknown option {option}"))
                }
                folder => {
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

    fn parse(args: &[&str]) -> Result<WebBuildArgs, String> {
        WebBuildArgs::parse(&args.iter().map(|&arg| arg.to_owned()).collect::<Vec<_>>())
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
