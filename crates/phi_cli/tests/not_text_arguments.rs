//! Tests that `phi` reads arguments that are not UTF-8. A folder on Linux can have such a name.
#![cfg(unix)]

use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::process::Command;

const NOT_TEXT: &[u8] = b"no-such-\xff";

fn first_line(args: &[&[u8]]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(args.iter().map(|arg| OsStr::from_bytes(arg)))
        .output()
        .expect("the phi binary runs");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    stderr.lines().next().unwrap_or_default().to_owned()
}

#[test]
fn a_folder_can_have_a_name_that_is_not_text() {
    let line = first_line(&[b"run", NOT_TEXT]);
    assert!(
        line.starts_with("Error running project 'no-such-\u{fffd}': failed to read"),
        "{line}"
    );
    assert_eq!(
        first_line(&[b"rpc", b"--project", NOT_TEXT, b"state"]),
        "No game uses RPC for no-such-\u{fffd}"
    );
}

#[test]
fn a_command_and_a_value_must_be_text() {
    let line = "the argument \"no-such-\u{fffd}\" is not UTF-8 text";
    let wrong: [&[&[u8]]; 4] = [
        &[b"run", b"game", b"--frames", NOT_TEXT],
        &[b"rpc", NOT_TEXT],
        &[b"rpc", b"state", NOT_TEXT],
        &[NOT_TEXT],
    ];
    for args in wrong {
        assert_eq!(first_line(args), line);
    }
}
