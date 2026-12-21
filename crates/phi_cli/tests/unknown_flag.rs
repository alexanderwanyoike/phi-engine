//! Tests what each `phi` command does with a flag that it does not know.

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

/// Each case gives one line on stderr, nothing on stdout and exit code 1.
fn assert_unknown_flag(cases: &[(&[&str], &str)]) {
    for (args, line) in cases {
        let output = phi(args);
        assert_eq!(text(&output.stderr), *line, "{args:?}");
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert_eq!(text(&output.stdout), "", "{args:?}");
    }
}

/// The project folder does not exist, so a run that ignores the flag fails in a different way and
/// opens no window.
#[test]
fn phi_run_refuses_an_unknown_flag_with_the_nearest_flag() {
    assert_unknown_flag(&[
        (
            &["run", "no-such-project", "--screenshoot", "x.png"],
            "unknown flag \"--screenshoot\". Did you mean \"--screenshot\"?\n",
        ),
        (
            &[
                "run",
                "no-such-project",
                "--screenshot",
                "x.png",
                "--frame",
                "2",
            ],
            "unknown flag \"--frame\". Did you mean \"--frames\"?\n",
        ),
        (
            &["run", "no-such-project", "--fast"],
            "unknown flag \"--fast\". Run phi --help to see the commands.\n",
        ),
    ]);
}
