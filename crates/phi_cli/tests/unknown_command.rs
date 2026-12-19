//! Tests what `phi` does with no command, with `--help` and with a command that it does not know.

use std::process::{Command, Output};

fn phi(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(args)
        .output()
        .expect("the phi binary runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn assert_help(help: &str, args: &[&str]) {
    assert!(help.contains("Usage:"), "{args:?}: {help}");
    assert!(help.contains("phi run <project_dir>"), "{args:?}: {help}");
}

#[test]
fn no_command_prints_the_help_to_stderr() {
    assert_help(&text(&phi(&[]).stderr), &[]);
}

/// A requested help goes to stdout, so that `phi --help | less` works.
#[test]
fn a_requested_help_prints_the_help_to_stdout() {
    for args in [&["--help"], &["-h"]] {
        let output = phi(args);
        assert_help(&text(&output.stdout), args);
        assert_eq!(text(&output.stderr), "", "{args:?}");
    }
}

#[test]
fn a_requested_help_exits_with_0_and_no_command_exits_with_1() {
    for (args, code) in [(&[][..], 1), (&["--help"], 0), (&["-h"], 0)] {
        assert_eq!(phi(args).status.code(), Some(code), "{args:?}");
    }
}

#[test]
fn an_unknown_command_gives_one_line_with_the_nearest_command() {
    for (command, line) in [
        (
            "version",
            "unknown command \"version\". Did you mean \"--version\"?\n",
        ),
        (
            "biuld",
            "unknown command \"biuld\". Did you mean \"build\"?\n",
        ),
        (
            "tpyes",
            "unknown command \"tpyes\". Did you mean \"types\"?\n",
        ),
        (
            "deploy",
            "unknown command \"deploy\". Run phi --help to see the commands.\n",
        ),
    ] {
        let output = phi(&[command]);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert_eq!(text(&output.stderr), line, "{command}");
        assert_eq!(text(&output.stdout), "", "{command}");
    }
}

#[test]
fn an_unknown_rpc_command_gives_one_line_with_the_nearest_rpc_command() {
    for (command, line) in [
        (
            "stat",
            "unknown rpc command \"stat\". Did you mean \"state\"?\n",
        ),
        (
            "play-clp",
            "unknown rpc command \"play-clp\". Did you mean \"play-clip\"?\n",
        ),
        (
            "teleport",
            "unknown rpc command \"teleport\". Run phi --help to see the commands.\n",
        ),
    ] {
        let output = phi(&["rpc", command]);
        assert_eq!(output.status.code(), Some(1), "{command}");
        assert_eq!(text(&output.stderr), line, "{command}");
        assert_eq!(text(&output.stdout), "", "{command}");
    }
}
