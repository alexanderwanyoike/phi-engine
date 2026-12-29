use std::path::PathBuf;

use phi_engine::render::RenderPreference;
use phi_engine::{RunMode, RunOptions};

use crate::arguments::Arguments;
use crate::flag::Flag;
use crate::screenshot_size::parse_screenshot_size;

const SCREENSHOT: Flag = Flag::value("--screenshot");
const FRAMES: Flag = Flag::value("--frames");
const SIZE: Flag = Flag::value("--size");
const RENDER_LEVEL: Flag = Flag::value("--render-level");
const SAVES: Flag = Flag::value("--saves");
const MCP: Flag = Flag::switch("--mcp");
const RPC: Flag = Flag::switch("--rpc");

const DEFAULT_FRAMES: u32 = 100;

/// The arguments of `phi run <project_dir> [options]`.
#[derive(Debug)]
pub struct RunArgs {
    pub project: PathBuf,
    pub mode: RunMode,
    pub options: RunOptions,
}

impl RunArgs {
    pub const FLAGS: &[Flag] = &[SCREENSHOT, FRAMES, SIZE, RENDER_LEVEL, SAVES, MCP, RPC];

    pub fn parse(args: &Arguments) -> Result<Self, String> {
        let project = args
            .project()?
            .ok_or("Missing <project_dir>. Example: phi run examples/neon_survivors")?;
        Ok(Self {
            project,
            mode: mode(args)?,
            options: RunOptions {
                level: level(args)?,
                saves: saves_folder(args)?,
            },
        })
    }
}

fn mode(args: &Arguments) -> Result<RunMode, String> {
    let frames = parsed(args, FRAMES, frame_count)?.unwrap_or(DEFAULT_FRAMES);
    let size = parsed(args, SIZE, parse_screenshot_size)?;
    Ok(if args.has(MCP) {
        RunMode::McpStdio
    } else if let Some(path) = args.value_of(SCREENSHOT) {
        RunMode::Screenshot {
            output_path: PathBuf::from(path),
            frames,
            size,
        }
    } else if args.has(RPC) {
        RunMode::WindowedWithRpc
    } else {
        RunMode::Windowed
    })
}

fn level(args: &Arguments) -> Result<Option<RenderPreference>, String> {
    parsed(args, RENDER_LEVEL, |level| {
        level
            .parse()
            .map_err(|error: <RenderPreference as std::str::FromStr>::Err| error.to_string())
    })
}

fn saves_folder(args: &Arguments) -> Result<Option<PathBuf>, String> {
    match args.value_of(SAVES).map(PathBuf::from) {
        Some(path) if path.exists() && !path.is_dir() => Err(format!(
            "--saves needs a folder, and {} is not a folder",
            path.display()
        )),
        folder => Ok(folder),
    }
}

fn frame_count(text: &str) -> Result<u32, String> {
    text.parse().map_err(|_| {
        format!("--frames needs a whole number of frames, such as 100, and not '{text}'")
    })
}

fn parsed<T>(
    args: &Arguments,
    flag: Flag,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Result<Option<T>, String> {
    args.text_of(flag)
        .map_err(|error| error.to_string())?
        .map(parse)
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arguments::parser_of;

    fn parse(args: &[&str]) -> Result<RunArgs, String> {
        let args = Arguments::read("run", RunArgs::FLAGS, &mut parser_of(args))
            .map_err(|error| error.to_string())?;
        RunArgs::parse(&args)
    }

    fn mode(args: &[&str]) -> RunMode {
        parse(args).unwrap().mode
    }

    #[test]
    fn a_normal_run_does_not_open_a_port() {
        let mode = mode(&["game"]);
        assert!(matches!(mode, RunMode::Windowed), "{mode:?}");
        let mode = RunMode::default();
        assert!(matches!(mode, RunMode::Windowed), "{mode:?}");
    }

    #[test]
    fn the_rpc_option_opens_a_window_that_phi_rpc_can_control() {
        let mode = mode(&["game", "--rpc"]);
        assert!(matches!(mode, RunMode::WindowedWithRpc), "{mode:?}");
    }

    #[test]
    fn a_run_can_choose_a_lower_render_level() {
        let level = |args: &[&str]| parse(args).map(|args| args.options.level);
        assert_eq!(
            level(&["game", "--render-level", "standard"]),
            Ok(Some(RenderPreference::Standard))
        );
        assert_eq!(level(&["game"]), Ok(None));
        assert!(level(&["game", "--render-level"]).is_err());
        assert!(level(&["game", "--render-level", "unknown"]).is_err());
    }

    #[test]
    fn a_screenshot_has_its_path_its_frames_and_its_size() {
        for (args, wanted) in [
            (&["game", "--screenshot", "a.png"][..], (100, None)),
            (
                &["--frames=3", "--size=64x32", "--screenshot=a.png", "game"],
                (3, Some((64, 32))),
            ),
        ] {
            let RunMode::Screenshot {
                output_path,
                frames,
                size,
            } = mode(args)
            else {
                panic!("not a screenshot run");
            };
            assert_eq!(output_path, PathBuf::from("a.png"));
            assert_eq!((frames, size), wanted, "{args:?}");
        }
    }
}
