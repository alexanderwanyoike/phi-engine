use std::ffi::OsStr;
use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Stdio};

use super::web_build_error::WebBuildError;

/// A program that the web build runs, and how to install it.
pub struct Tool {
    pub name: &'static str,
    pub install: String,
}

impl Tool {
    /// Runs the tool, and gives its standard output. Its errors go to the terminal.
    pub fn run<I, S>(&self, args: I) -> Result<Vec<u8>, WebBuildError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.output(Command::new(self.name).args(args))
    }

    /// Runs the tool in a folder, because some tools read settings from their folder.
    pub fn run_in<I, S>(&self, folder: &Path, args: I) -> Result<Vec<u8>, WebBuildError>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        self.output(Command::new(self.name).current_dir(folder).args(args))
    }

    fn output(&self, command: &mut Command) -> Result<Vec<u8>, WebBuildError> {
        let output = command
            .stderr(Stdio::inherit())
            .output()
            .map_err(|source| match source.kind() {
                ErrorKind::NotFound => WebBuildError::MissingTool {
                    tool: self.name,
                    install: self.install.clone(),
                },
                _ => WebBuildError::ToolStart {
                    tool: self.name,
                    source,
                },
            })?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(WebBuildError::ToolFailed {
                tool: self.name,
                status: output.status,
            })
        }
    }
}
