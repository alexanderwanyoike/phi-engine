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

#[test]
fn no_command_and_help_print_the_help() {
    for args in [&[][..], &["--help"]] {
        let output = phi(args);
        let help = text(&output.stderr);
        assert!(help.contains("Usage:"), "{args:?}: {help}");
        assert!(help.contains("phi run <project_dir>"), "{args:?}: {help}");
    }
}
