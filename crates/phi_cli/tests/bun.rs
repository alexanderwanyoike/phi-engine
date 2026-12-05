//! Tests the messages of `phi run` and `phi build --web` when Bun is missing or too old.
// The tests make a fake Bun as a shell script.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const INSTALL_LINUX_MACOS: &str = "curl -fsSL https://bun.com/install | bash";
const INSTALL_WINDOWS: &str = "powershell -c \"irm bun.sh/install.ps1|iex\"";

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// An empty folder for one test, for the programs on PATH and the output.
fn work_folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("bun_{name}"));
    match fs::remove_dir_all(&folder) {
        Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
            panic!("cannot remove {}: {err}", folder.display())
        }
        _ => {}
    }
    fs::create_dir_all(folder.join("bin")).expect("the tools folder");
    folder
}

/// Writes a Bun that gives only a version.
fn fake_bun(work: &Path, version: &str) {
    fake_bun_script(work, &format!("echo {version}"));
}

fn fake_bun_script(work: &Path, script: &str) {
    let bun = work.join("bin/bun");
    fs::write(&bun, format!("#!/bin/sh\n{script}\n")).expect("the fake Bun");
    fs::set_permissions(&bun, fs::Permissions::from_mode(0o755)).expect("an executable");
}

/// Runs phi with only the tools folder of the work folder on PATH.
fn phi(work: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_phi"))
        .args(args)
        .env("PATH", work.join("bin"))
        .current_dir(work)
        .output()
        .expect("the phi binary runs")
}

fn run(work: &Path) -> Output {
    let project = fixture("screenshot_ok");
    phi(
        work,
        &[
            "run",
            project.to_str().expect("a UTF-8 path"),
            "--screenshot",
            "shot.png",
            "--frames",
            "1",
        ],
    )
}

fn build_web(work: &Path) -> Output {
    let project = fixture("web_two_scenes");
    phi(
        work,
        &[
            "build",
            "--web",
            project.to_str().expect("a UTF-8 path"),
            "--out",
            "web",
        ],
    )
}

fn assert_missing_bun_message(output: &Output, command: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{command}: {stderr}");
    for text in [
        "Phi needs Bun 1.1.30 or later",
        "`bun` is not on PATH",
        INSTALL_LINUX_MACOS,
        INSTALL_WINDOWS,
        "open a new terminal",
    ] {
        assert!(
            stderr.contains(text),
            "{command} does not say {text}: {stderr}"
        );
    }
}

fn assert_old_bun_message(output: &Output, command: &str) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{command}: {stderr}");
    for text in [
        "Phi needs Bun 1.1.30 or later",
        "`bun --version` gives 1.0.0",
        "bun upgrade",
    ] {
        assert!(
            stderr.contains(text),
            "{command} does not say {text}: {stderr}"
        );
    }
}

#[test]
fn a_run_without_bun_says_how_to_install_it() {
    let work = work_folder("run_missing");
    let output = run(&work);
    assert_missing_bun_message(&output, "phi run");
    assert!(!work.join("shot.png").exists(), "the run made a picture");
}

#[test]
fn a_run_with_an_old_bun_says_to_upgrade_it() {
    let work = work_folder("run_old");
    fake_bun(&work, "1.0.0");
    let output = run(&work);
    assert_old_bun_message(&output, "phi run");
    assert!(!work.join("shot.png").exists(), "the run made a picture");
}

#[test]
fn a_web_build_without_bun_says_how_to_install_it() {
    let work = work_folder("build_missing");
    let output = build_web(&work);
    assert_missing_bun_message(&output, "phi build --web");
    assert!(
        !work.join("web").exists(),
        "the build made the output folder"
    );
}

#[test]
fn a_web_build_with_an_old_bun_says_to_upgrade_it() {
    let work = work_folder("build_old");
    fake_bun(&work, "1.0.0");
    let output = build_web(&work);
    assert_old_bun_message(&output, "phi build --web");
    assert!(
        !work.join("web").exists(),
        "the build made the output folder"
    );
}

#[test]
fn a_bun_that_fails_without_a_message_gives_its_exit_code() {
    let work = work_folder("run_failing");
    fake_bun_script(&work, "exit 3");
    let output = run(&work);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("`bun --version`") && stderr.contains("exit status: 3"),
        "{stderr}"
    );
}
