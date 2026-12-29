//! Tests that `phi rpc` gives the flag that is wrong, before it looks for a game.

use std::process::Command;

fn stderr(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg("rpc")
        .args(args)
        .output()
        .expect("the phi binary runs");
    assert_eq!(output.status.code(), Some(1), "{args:?}");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn a_wrong_project_flag_gives_the_text_of_each_other_flag() {
    for (args, line) in [
        (
            &["state", "--project"][..],
            "flag \"--project\" needs a value.",
        ),
        (
            &["--project", "a", "state", "--project", "b"],
            "give --project only one time",
        ),
        (
            &["--project", "a", "--project", "b", "state"],
            "give --project only one time",
        ),
        (
            &["state", "--project", "a", "--project", "b"],
            "give --project only one time",
        ),
    ] {
        assert_eq!(stderr(args), format!("{line}\n"), "{args:?}");
    }
}

#[test]
fn a_wrong_flag_of_a_command_gives_its_name_and_no_usage() {
    for (args, reason) in [
        (
            &["play-clip", "7", "Bend", "--time"][..],
            "flag \"--time\" needs a value.",
        ),
        (
            &["play-clip", "7", "Bend", "--loop", "--loop"],
            "give --loop only one time",
        ),
        (
            &["apply-impulse", "12", "--impulse", "0,5", "--impulse=0,6"],
            "give --impulse only one time",
        ),
        (
            &["window-mode", "borderless", "--keep", "--keep"],
            "give --keep only one time",
        ),
        (
            &["audio-stop", "3", "--fade"],
            "flag \"--fade\" needs a value.",
        ),
        (
            &["audio-stop", "3", "--fade="],
            "flag \"--fade\" needs a value.",
        ),
    ] {
        let line = format!("invalid RPC command or argument: {reason}");
        assert_eq!(stderr(args), format!("{line}\n"), "{args:?}");
    }
}

/// The project has no game, so arguments that phi accepts end in this error.
#[test]
fn the_project_flag_can_come_at_each_place() {
    for args in [
        &["--project", "no-such-project", "clip-state", "7"][..],
        &["clip-state", "--project", "no-such-project", "7"],
        &["clip-state", "7", "--project=no-such-project"],
        &["fog", "-0.5", "--project", "no-such-project"],
    ] {
        let error = stderr(args);
        assert!(
            error.starts_with("No game uses RPC for no-such-project\n"),
            "{error}"
        );
    }
}

#[test]
fn a_word_that_the_command_does_not_take_is_refused() {
    for args in [
        &["state", "extra"][..],
        &["list", "extra"],
        &["export", "extra"],
        &["mcp-bridge", "extra"],
        &["bloom", "0.5", "0.6"],
        &["step", "6", "7"],
        &["set-graphics", "{}", "extra"],
        &["render-level", "basic", "extra"],
    ] {
        let error = stderr(&[args, &["--project", "no-such-project"]].concat());
        assert!(
            error.starts_with("invalid RPC command or argument\n"),
            "{args:?}: {error}"
        );
    }
}

#[test]
fn a_wrong_number_gives_one_line_and_no_usage() {
    for (args, line) in [
        (
            &["bloom"][..],
            "bloom needs a finite number, such as 0.5. It got no number.\n",
        ),
        (
            &["step", "many"],
            "step needs a whole number of steps, such as 6. It got many.\n",
        ),
        (
            &["sky-turn", "east"],
            "sky-turn needs a finite number of radians, such as 1.5. It got east.\n",
        ),
    ] {
        assert_eq!(stderr(args), line, "{args:?}");
    }
}
