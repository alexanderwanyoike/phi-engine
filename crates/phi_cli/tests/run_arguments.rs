//! Tests that `phi run` refuses a wrong argument with its cause, and does not use a default.

use std::process::Command;

/// The project folder does not exist, so a run that accepts the arguments fails in a different way
/// and opens no window.
fn assert_refused(cases: &[(&[&str], &str)]) {
    for (args, line) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["run", "no-such-project"])
            .args(*args)
            .output()
            .expect("the phi binary runs");
        assert_eq!(String::from_utf8_lossy(&output.stderr), *line, "{args:?}");
        assert_eq!(output.status.code(), Some(1), "{args:?}");
    }
}

#[test]
fn a_flag_with_no_value_is_not_the_default() {
    assert_refused(&[
        (
            &["--screenshot", "x.png", "--frames"],
            "flag \"--frames\" needs a value.\n",
        ),
        (
            &["--screenshot", "--frames", "3"],
            "flag \"--screenshot\" needs a value.\n",
        ),
        (
            &["--screenshot", "x.png", "--size"],
            "flag \"--size\" needs a value.\n",
        ),
        (&["--saves"], "flag \"--saves\" needs a value.\n"),
        (
            &["--render-level"],
            "flag \"--render-level\" needs a value.\n",
        ),
    ]);
}

#[test]
fn a_frame_count_is_a_whole_number() {
    for value in ["-1e3", "-1", "2.5", "many"] {
        let line =
            format!("--frames needs a whole number of frames, such as 100, and not '{value}'\n");
        assert_refused(&[
            (&["--screenshot", "x.png", "--frames", value], &line),
            (
                &["--screenshot", "x.png", &format!("--frames={value}")],
                &line,
            ),
            (&["--rpc", "--frames", value], &line),
        ]);
    }
}

#[test]
fn a_flag_that_comes_two_times_is_refused() {
    assert_refused(&[
        (
            &["--screenshot", "x.png", "--frames", "2", "--frames", "3"],
            "give --frames only one time\n",
        ),
        (
            &["--screenshot", "x.png", "--screenshot=y.png"],
            "give --screenshot only one time\n",
        ),
        (&["--rpc", "--rpc"], "give --rpc only one time\n"),
    ]);
}

#[test]
fn a_second_project_folder_is_refused() {
    assert_refused(&[
        (&["extra"], "give only one project folder\n"),
        (&["--rpc", "extra"], "give only one project folder\n"),
    ]);
}
