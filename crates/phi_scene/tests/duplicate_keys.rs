//! A scene or prefab file with a key two times in one object would lose the first value.

use phi_scene::{parse_prefab_json, parse_scene_json};

fn assert_second_key(error: &str, path: &str, key: &str) {
    assert!(
        error.contains(&format!(
            "{path}: the object has the key \"{key}\" two times at line "
        )),
        "{error}"
    );
}

#[test]
fn a_scene_refuses_a_key_two_times_with_its_json_path() {
    for (scene, path, key) in [
        (
            r#"{"version":23,"entities":[{"name":"a","name":"b"}]}"#,
            "entities[0].name",
            "name",
        ),
        (
            r#"{"version":23,"version":23,"entities":[]}"#,
            "version",
            "version",
        ),
        (
            r#"{"version":23,"entities":[{"children":[{},{"transform2d":{"z":1,"z":2}}]}]}"#,
            "entities[0].children[1].transform2d.z",
            "z",
        ),
    ] {
        let error = parse_scene_json(scene.as_bytes())
            .expect_err("a key two times is an error")
            .to_string();
        assert_second_key(&error, path, key);
    }
}

#[test]
fn a_prefab_refuses_a_key_two_times_with_its_json_path() {
    for (prefab, path, key) in [
        (
            r#"{"version":23,"root":{"name":"a","children":[{"name":"b","name":"c"}]}}"#,
            "root.children[0].name",
            "name",
        ),
        (
            r#"{"version":23,"root":{"scripts":[{"component":"Lamp","props":{"lit":true,"lit":false}}]}}"#,
            "root.scripts[0].props.lit",
            "lit",
        ),
    ] {
        let error = parse_prefab_json(prefab.as_bytes())
            .expect_err("a key two times is an error")
            .to_string();
        assert_second_key(&error, path, key);
    }
}

#[test]
fn a_scene_error_gives_the_path_one_time() {
    let error = parse_scene_json(br#"{"version":23,"entities":[{"name":"a","name":"b"}]}"#)
        .expect_err("a key two times is an error")
        .to_string();
    assert_eq!(
        error,
        "entities[0].name: the object has the key \"name\" two times at line 1 column 44"
    );
}

#[test]
fn a_prefab_error_gives_the_line_in_the_file() {
    let prefab =
        "{\n  \"version\": 23,\n  \"root\": {\n    \"name\": \"a\",\n    \"name\": \"b\"\n  }\n}\n";
    let error = parse_prefab_json(prefab.as_bytes())
        .expect_err("a key two times is an error")
        .to_string();
    assert_eq!(
        error,
        "root.name: the object has the key \"name\" two times at line 5 column 10"
    );
}

#[test]
fn a_typed_error_and_a_key_two_times_give_one_path_form() {
    let file = "assets/models/characters/harrow-moves.glb";
    let scene = |contact: &str| {
        format!(
            r#"{{"version":23,"entities":[{{"model":"assets/models/characters/harrow.glb","animator":{{"clip_files":{{"{file}":{{"Crush":{{"contact":{contact}}}}}}}}}}}]}}"#
        )
    };
    let path = format!("entities[0].animator.clip_files[\"{file}\"].Crush.contact");
    let typed = parse_scene_json(scene("\"x\"").as_bytes())
        .expect_err("a contact time is a number")
        .to_string();
    assert!(typed.starts_with(&format!("{path}: ")), "{typed}");
    let twice = parse_scene_json(scene("0.4, \"contact\": 0.5").as_bytes())
        .expect_err("a key two times is an error")
        .to_string();
    assert_second_key(&twice, &path, "contact");
}
