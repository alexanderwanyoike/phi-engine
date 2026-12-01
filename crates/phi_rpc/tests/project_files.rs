//! Tests the local files that Phi makes in a project.

use std::fs;
use std::path::{Path, PathBuf};

use phi_rpc::{RpcSession, RpcTcpServer};

/// Makes an empty project folder for one test.
fn project(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("project_files")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    folder
}

#[cfg(unix)]
#[test]
fn only_the_owner_can_read_the_session_file() {
    use std::os::unix::fs::PermissionsExt;

    let project = project("private_session");
    let server = RpcTcpServer::start().unwrap();
    // The second save must not keep the permissions of an old file.
    for _ in 0..2 {
        server.session().save(&project).unwrap();
        let file = project.join(".phi/rpc.json");
        let mode = fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    }
    let loaded = RpcSession::load(&project).unwrap();
    assert_eq!(loaded.addr, server.session().addr);
}

#[test]
fn git_ignores_the_files_that_phi_makes() {
    let project = project("git_ignore");
    let server = RpcTcpServer::start().unwrap();
    server.session().save(&project).unwrap();
    let rules = fs::read_to_string(project.join(".phi/.gitignore")).unwrap_or_default();
    assert_eq!(rules, "*\n");
}

#[cfg(unix)]
#[test]
fn phi_does_not_write_through_a_symbolic_link_to_a_different_folder() {
    let outside = project("link_target");
    let project = project("linked_folder");
    std::os::unix::fs::symlink(&outside, project.join(".phi")).unwrap();
    let server = RpcTcpServer::start().unwrap();
    assert!(server.session().save(&project).is_err());
    assert_eq!(fs::read_dir(&outside).unwrap().count(), 0);
}
