use serde_json::{json, Value};

use crate::flags::{split_words, Word};
use crate::rpc_args::{check_rpc_flags, rpc_command};

/// The method and the parameters of a `phi rpc` command, with the flag check before it.
fn request(words: &[&str]) -> Result<(&'static str, Value), String> {
    let words = split_words(words);
    check_rpc_flags(&words)?;
    let (Word::Value(command), args) = words.split_first().unwrap() else {
        panic!("the first word is the command");
    };
    rpc_command(command, args).map_err(|error| error.to_string())
}

#[test]
fn the_commands_send_the_same_calls_as_the_rpc_cases() {
    let cases: Vec<Value> = serde_json::from_str(include_str!(
        "../../../phi_rpc/tests/physics_tools/cases.json"
    ))
    .unwrap();
    for case in cases {
        let words: Vec<&str> = case["cli"]
            .as_array()
            .unwrap()
            .iter()
            .map(|word| word.as_str().unwrap())
            .collect();
        let (method, params) = request(&words).unwrap();
        assert_eq!(method, case["method"], "{words:?}");
        assert_eq!(params, case["params"], "{words:?}");
    }
}

#[test]
fn a_negative_number_and_a_value_after_an_equals_sign_are_vectors() {
    let words = [
        "overlap",
        "3d",
        "--shape={\"box\":{}}",
        "--position",
        "-1,-2.5,0",
    ];
    assert_eq!(
        request(&words).unwrap(),
        (
            "physics.overlap",
            json!({ "dimension": "3d", "shape": { "box": {} }, "position": [-1.0, -2.5, 0.0] })
        )
    );
}

#[test]
fn a_wrong_count_of_numbers_goes_to_the_game_for_its_error() {
    let words = [
        "ray-cast",
        "2d",
        "--from",
        "0,1,2",
        "--direction",
        "1,0",
        "--max-distance",
        "8",
    ];
    assert_eq!(request(&words).unwrap().1["from"], json!([0.0, 1.0, 2.0]));
}

#[test]
fn a_vector_of_an_impulse_that_is_not_finite_gives_a_correct_example() {
    for (flag, value) in [
        ("--impulse", "0,up"),
        ("--at", "1,NaN,0"),
        ("--at", "1,,0"),
        ("--at", "hit.point"),
    ] {
        let mut words = vec!["apply-impulse", "12", flag, value];
        if flag == "--at" {
            words.extend(["--impulse", "0,5,0"]);
        }
        assert_eq!(
            request(&words).unwrap_err(),
            format!(
                "{flag} needs finite numbers with commas between them, such as {flag} 1,2 in 2D \
                 or {flag} 1,2,0 in 3D. It got \"{value}\"."
            )
        );
    }
}

#[test]
fn a_wrong_physics_command_sends_no_call() {
    let ray = ["--from", "0,1", "--direction", "1,0", "--max-distance", "8"];
    let with_ray = |words: &[&'static str]| [words, &ray].concat();
    for words in [
        with_ray(&["ray-cast"]),
        with_ray(&["ray-cast", "4d"]),
        with_ray(&["ray-cast", "2d", "--from", "0,1"]),
        with_ray(&["ray-cast", "2d", "--mask", "walls,"]),
        with_ray(&["ray-cast", "2d", "--exclude", "Wall"]),
        with_ray(&["ray-cast", "2d", "--shape", "{}"]),
        with_ray(&["shape-cast", "2d"]),
        with_ray(&["shape-cast", "2d", "--shape", "circle"]),
        vec![
            "ray-cast",
            "2d",
            "--from",
            "0,one",
            "--direction",
            "1,0",
            "--max-distance",
            "8",
        ],
        vec!["ray-cast", "2d", "--from", "0,1", "--direction", "1,0"],
        vec!["overlap", "2d", "--shape", "{\"circle\":{}}"],
        vec!["overlap", "2d", "--position", "0,1"],
        vec!["apply-impulse", "--impulse", "0,5"],
        vec!["apply-impulse", "12"],
        vec!["apply-impulse", "Crate", "--impulse", "0,5"],
        vec!["apply-impulse", "12", "--at", "0,1"],
        vec!["apply-impulse", "12", "--impulse", "0,5", "--at"],
        vec![
            "apply-impulse",
            "12",
            "--impulse",
            "0,5",
            "--at",
            "0,1",
            "--at",
            "0,2",
        ],
        vec!["apply-impulse", "12", "--impulse", "0,5", "0,1"],
        vec!["set-body", "12"],
        vec!["set-body", "Crate", "{}"],
        vec!["set-body", "12", "dynamic"],
        vec!["set-body", "12", "[]"],
        vec!["set-body", "12", "{}", "{}"],
        vec!["set-character-body", "12"],
        vec!["set-character-body", "12", "[]"],
        vec!["set-collider", "12", "{}"],
        vec!["set-collider", "12", "4d", "{}"],
        vec!["set-collider", "2d", "12", "{}"],
        vec!["set-joint", "12"],
        vec!["set-joint", "Panel", "{}"],
        vec!["set-joint", "12", "hinge"],
        vec!["physics", "2d"],
        vec!["set-physics"],
        vec!["set-physics", "--debug-view"],
        vec!["set-physics", "--debug-view", "yes"],
        vec!["set-physics", "--gravity", "0,1", "--gravity", "0,2"],
        vec!["set-physics", "--layers", "default"],
    ] {
        assert!(request(&words).is_err(), "{words:?}");
    }
}

#[test]
fn a_vector_that_starts_with_a_negative_number_follows_a_space_or_an_equals_sign() {
    for words in [
        vec![
            "apply-impulse",
            "12",
            "--impulse",
            "-1,5,-0.5",
            "--at",
            "-1,2,3",
        ],
        vec!["apply-impulse", "12", "--impulse=-1,5,-0.5", "--at=-1,2,3"],
    ] {
        assert_eq!(
            request(&words).unwrap(),
            (
                "physics.apply_impulse",
                json!({ "id": 12, "impulse": [-1.0, 5.0, -0.5], "at": [-1.0, 2.0, 3.0] })
            ),
            "{words:?}"
        );
    }
}
