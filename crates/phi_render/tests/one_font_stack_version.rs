//! docs/adr/0006-one-cosmic-text-version.md gives the reason for one version of each crate.

const ONE_VERSION: [&str; 3] = ["cosmic-text", "swash", "skrifa"];

#[test]
fn the_lock_file_has_one_version_of_each_font_crate() {
    let lock = include_str!("../../../Cargo.lock");
    for name in ONE_VERSION {
        let versions = lock
            .lines()
            .filter(|line| *line == format!("name = \"{name}\""))
            .count();
        assert_eq!(versions, 1, "Cargo.lock has {versions} versions of {name}");
    }
}
