//! The folder of a game. Its name is correct on Windows, macOS and Linux.

use std::path::Path;

use phi_storage::game_folder;

fn folder_name(game: &str) -> String {
    let user = Path::new("user");
    let folder = game_folder(user, game);
    assert_eq!(folder.parent(), Some(user.join("phi/games").as_path()));
    folder.file_name().unwrap().to_str().unwrap().to_owned()
}

#[test]
fn a_game_name_becomes_one_folder_name() {
    for (game, folder) in [
        ("Neon Survivors", "Neon Survivors"),
        (" Caf\u{e9} 2_b-c ", "Caf\u{e9} 2_b-c"),
        ("a/b", "a_b"),
        ("../a\\b:c.", "___a_b_c_"),
        ("", "_"),
        ("..", "__"),
    ] {
        assert_eq!(folder_name(game), folder);
    }
}

#[test]
fn a_game_with_the_name_of_a_windows_device_gets_a_correct_folder() {
    for (game, folder) in [
        ("CON", "CON_"),
        ("nul", "nul_"),
        ("Com1", "Com1_"),
        ("LPT\u{b2}", "LPT\u{b2}_"),
        ("Console", "Console"),
        ("COM", "COM"),
        ("CON 2", "CON 2"),
    ] {
        assert_eq!(folder_name(game), folder);
    }
}
