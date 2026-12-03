//! Tests `phi --version`, which the installers use to check the installed `phi`.

use std::process::{Command, Output};

fn phi(arg: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .arg(arg)
        .output()
        .expect("the phi binary runs")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn version_and_its_short_form_print_the_package_version() {
    for option in ["--version", "-V"] {
        let output = phi(option);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{option}: {}",
            text(&output.stderr)
        );
        assert_eq!(
            text(&output.stdout),
            format!("phi {}\n", env!("CARGO_PKG_VERSION")),
            "{option}"
        );
    }
}

#[test]
fn the_help_lists_the_version_option() {
    let output = phi("--help");
    let help = text(&output.stderr);
    assert!(
        help.contains("phi --version") && help.contains("-V"),
        "{help}"
    );
}
