//! The rules for the name of a save and of a slot. They are the same on all systems, so a game
//! that works on Linux also works on Windows.

use phi_storage::SaveName;

fn refusal(name: &str) -> String {
    name.parse::<SaveName>()
        .expect_err("the name is not correct")
        .to_string()
}

#[test]
fn a_name_has_1_to_64_letters_digits_hyphens_and_underscores() {
    let longest = "a".repeat(64);
    for name in ["main", "A", "slot-2", "best_score", "0", &longest] {
        let correct: SaveName = name.parse().unwrap();
        assert_eq!(correct.as_str(), name);
    }

    assert_eq!(
        refusal("my save"),
        "a save name has 1 to 64 letters, digits, - and _, such as 'progress', and not 'my save'"
    );
    let too_long = "a".repeat(65);
    for name in [
        "",
        "../main",
        "a/b",
        "a\\b",
        "main.bak",
        "caf\u{e9}",
        &too_long,
    ] {
        assert!(refusal(name).ends_with(&format!("and not '{name}'")));
    }
}

#[test]
fn the_name_of_a_windows_device_is_an_error() {
    assert_eq!(
        refusal("con"),
        "'con' is the name of a device on Windows, so a save cannot have this name"
    );
    for name in ["CON", "Prn", "aux", "nul", "com1", "LPT9", "COM0", "lpt0"] {
        assert!(refusal(name).contains("a device on Windows"), "{name}");
    }
    for name in ["console", "com", "com10", "lpt"] {
        assert!(name.parse::<SaveName>().is_ok(), "{name}");
    }
}
