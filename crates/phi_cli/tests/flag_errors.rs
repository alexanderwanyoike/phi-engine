//! Tests that the project commands name a flag with no value and a flag that comes two times.

use std::process::Command;

#[test]
fn a_flag_with_no_value_or_two_times_gives_its_name() {
    for (args, line) in [
        (
            &["new", "game", "--template"][..],
            "flag \"--template\" needs a value.\n",
        ),
        (
            &["new", "game", "--template", "2d", "--template", "3d"],
            "give --template only one time\n",
        ),
        (&["new", "--list", "--list"], "give --list only one time\n"),
        (
            &["build", "--web", "game", "--out"],
            "flag \"--out\" needs a value.\n",
        ),
        (
            &["build", "--web", "game", "--out", "a", "--out=b"],
            "give --out only one time\n",
        ),
        (
            &["types", "no-such-project", "--check", "--check"],
            "give --check only one time\n",
        ),
        (
            &["asset", "inspect", "a.glb", "--json", "--json"],
            "give --json only one time\n",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(args)
            .current_dir(env!("CARGO_TARGET_TMPDIR"))
            .output()
            .expect("the phi binary runs");
        assert_eq!(String::from_utf8_lossy(&output.stderr), line, "{args:?}");
        assert_eq!(output.status.code(), Some(1), "{args:?}");
    }
}
