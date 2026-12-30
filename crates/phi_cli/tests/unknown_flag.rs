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
            &["run", "no-such-project", "--screenshot", "--frams", "3"],
            "unknown flag \"--frams\". Did you mean \"--frames\"?\n",
        ),
        (
            &["run", "no-such-project", "--fast"],
            "unknown flag \"--fast\". Run phi --help to see the flags of phi run.\n",
        ),
    ]);
}

/// The folders and files do not exist, and phi rpc checks its arguments before it looks for a
/// game, so no case makes or changes a file.
#[test]
fn each_other_command_refuses_an_unknown_flag_with_the_nearest_flag() {
    assert_unknown_flag(&[
        (
            &["new", "no-such-project", "--templat", "2d"],
            "unknown flag \"--templat\". Did you mean \"--template\"?\n",
        ),
        (
            &["types", "no-such-project", "--chek"],
            "unknown flag \"--chek\". Did you mean \"--check\"?\n",
        ),
        (
            &["build", "--web", "no-such-project", "--outt", "dist"],
            "unknown flag \"--outt\". Did you mean \"--out\"?\n",
        ),
        (
            &["asset", "inspect", "no-such-model.glb", "--jsno"],
            "unknown flag \"--jsno\". Did you mean \"--json\"?\n",
        ),
        (
            &["rpc", "--projct", "no-such-project", "state"],
            "unknown flag \"--projct\". Did you mean \"--project\"?\n",
        ),
        (
            &["rpc", "play-clip", "1", "walk", "--lop"],
            "unknown flag \"--lop\". Did you mean \"--loop\"?\n",
        ),
        (
            &["rpc", "particles-set", "1", "--plya"],
            "unknown flag \"--plya\". Did you mean \"--play\"?\n",
        ),
        (
            &["rpc", "capture", "--render-textur", "minimap"],
            "unknown flag \"--render-textur\". Did you mean \"--render-texture\"?\n",
        ),
        (
            &["rpc", "sky", "skies/dusk.mat", "--param", "{}"],
            "unknown flag \"--param\". Did you mean \"--params\"?\n",
        ),
        (
            &["rpc", "stop-layer", "1", "upper", "--crosfade", "0.2"],
            "unknown flag \"--crosfade\". Did you mean \"--crossfade\"?\n",
        ),
        (
            &["rpc", "state", "--json"],
            "unknown flag \"--json\". phi rpc state takes no flags.\n",
        ),
        (
            &["rpc", "--fast", "state"],
            "unknown flag \"--fast\". Run phi --help to see the flags of phi rpc.\n",
        ),
        (
            &["rpc", "play-clip", "1", "walk", "--fast"],
            "unknown flag \"--fast\". Run phi --help to see the flags of phi rpc play-clip.\n",
        ),
        (
            &["build-web-engine", "dist", "--fast"],
            "unknown flag \"--fast\". phi build-web-engine takes no flags.\n",
        ),
    ]);
}

/// A negative number is a value and not a flag, so phi rpc checks the folder and not the flags.
#[test]
fn a_negative_number_is_a_value() {
    let output = phi(&["rpc", "--project", "no-such-project", "fog", "-0.5"]);
    let stderr = text(&output.stderr);
    assert!(
        stderr.starts_with("No game uses RPC for no-such-project\n"),
        "{stderr}"
    );
    assert_eq!(output.status.code(), Some(1));
}

/// A value after `=` belongs to its flag, so a flag that takes no value refuses it.
#[test]
fn a_switch_refuses_a_value_after_an_equals_sign() {
    assert_unknown_flag(&[
        (
            &["run", "no-such-project", "--mcp=false"],
            "flag \"--mcp\" takes no value.\n",
        ),
        (
            &["types", "no-such-project", "--check=x"],
            "flag \"--check\" takes no value.\n",
        ),
    ]);
}

/// An unknown rpc command gives the line of an unknown command also when a flag follows it.
#[test]
fn an_unknown_rpc_command_with_a_flag_gets_the_command_hint() {
    assert_unknown_flag(&[(
        &["rpc", "--project", "no-such-project", "stat", "--json"],
        "unknown rpc command \"stat\". Did you mean \"state\"?\n",
    )]);
}

/// An empty value is not a path, a size or a folder.
#[test]
fn a_value_flag_refuses_an_empty_value() {
    assert_unknown_flag(&[
        (
            &["run", "no-such-project", "--screenshot="],
            "flag \"--screenshot\" needs a value.\n",
        ),
        (
            &["rpc", "--project=", "state"],
            "flag \"--project\" needs a value.\n",
        ),
    ]);
}

/// phi gives no arguments to another program, so it has no `--` separator.
#[test]
fn phi_refuses_the_separator() {
    assert_unknown_flag(&[
        (
            &["run", "no-such-project", "--", "--frames", "3"],
            "phi takes no \"--\" separator.\n",
        ),
        (
            &["rpc", "--project", "no-such-project", "--", "state"],
            "phi takes no \"--\" separator.\n",
        ),
    ]);
}
