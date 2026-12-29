use std::path::PathBuf;

use crate::arguments::Arguments;
use crate::flag::Flag;

/// The arguments of `phi build --web <project> --out <dir>`.
#[derive(Debug, PartialEq, Eq)]
pub struct WebBuildArgs {
    pub project: PathBuf,
    pub out: PathBuf,
}

const WEB: Flag = Flag::switch("--web");
const OUT: Flag = Flag::value("--out");

impl WebBuildArgs {
    pub const FLAGS: &[Flag] = &[WEB, OUT];

    pub fn parse(args: &Arguments) -> Result<Self, String> {
        let project = args.project()?;
        if !args.has(WEB) {
            return Err("phi build makes only web builds now. Give --web".to_owned());
        }
        let out = args.value_of(OUT);
        Ok(Self {
            project: project.ok_or("give the project folder")?,
            out: out.ok_or("give the output folder with --out")?.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arguments::parser_of;

    fn parse(args: &[&str]) -> Result<WebBuildArgs, String> {
        let args = Arguments::read("build", WebBuildArgs::FLAGS, &mut parser_of(args))
            .map_err(|error| error.to_string())?;
        WebBuildArgs::parse(&args)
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
