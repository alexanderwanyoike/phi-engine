//! Tests that a JSON argument of `phi rpc` with a key two times stops the command with the path
//! of the key, before the command looks for a game.

use std::process::Command;

#[test]
fn a_json_argument_with_a_key_two_times_gives_the_path_of_the_key() {
    for (args, path) in [
        (
            vec!["set-graphics", r#"{"bloom":true,"bloom":false}"#],
            "bloom",
        ),
        (
            vec![
                "sky",
                "skies/dusk.mat",
                "--params",
                r#"{"tint":[1,0,0],"tint":[0,1,0]}"#,
            ],
            "tint",
        ),
        (
            vec!["mesh-material", "7", r#"{"color":{"r":1,"r":0}}"#],
            "color.r",
        ),
        (
            vec![
                "particles-emitter",
                "7",
                "sparks",
                "--set",
                r#"{"rate":4,"rate":8}"#,
            ],
            "rate",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("rpc")
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        let key = path.rsplit('.').next().unwrap();
        assert!(!output.status.success(), "{args:?}");
        assert!(
            stderr.contains(&format!(
                r#"{path}: the object has the key "{key}" two times"#
            )),
            "{args:?}: {stderr}"
        );
    }
}
