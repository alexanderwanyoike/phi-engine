//! kira replaced rodio. A second cpal would open a second audio stack, so the lock file keeps one.

fn versions(name: &str) -> usize {
    include_str!("../../../Cargo.lock")
        .lines()
        .filter(|line| *line == format!("name = \"{name}\""))
        .count()
}

#[test]
fn the_lock_file_has_one_cpal_version_and_no_rodio() {
    assert_eq!(
        versions("cpal"),
        1,
        "Cargo.lock has {} versions of cpal",
        versions("cpal")
    );
    assert_eq!(versions("rodio"), 0, "Cargo.lock still has rodio");
}
