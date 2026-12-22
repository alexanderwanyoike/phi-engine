//! Scripts save and load their data in the store of the game.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use phi_core::{App, Name};
use phi_engine::storage::{LoadedSave, Storage, StorageTarget};
use phi_engine::LoadedProject;
use phi_script::{ScriptRuntime, ScriptSource};
use serde_json::{json, Value};

const DT: f32 = 1.0 / 60.0;
const GAME: &str = "Script saves";

/// The game with one entity that has the script `component`, before its first frame. Its saves
/// are in memory.
fn build(component: &str, props: &Value) -> App {
    let scripts =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/script_saves/scripts/index.ts");
    LoadedProject::from_sources(
        &manifest(),
        BTreeMap::from([("scenes/main.scn".to_owned(), scene(component, props))]),
        BTreeMap::new(),
        BTreeMap::new(),
        ScriptSource::Watched(scripts),
    )
    .unwrap()
    .build_app(true)
    .unwrap()
}

fn manifest() -> String {
    format!("[project]\nname = '{GAME}'\nentry_scene = 'scenes/main.scn'\n")
}

fn scene(component: &str, props: &Value) -> String {
    json!({
        "version": 22,
        "entities": [{
            "name": "Saves",
            "transform2d": { "position": [0, 0], "rotation": 0, "scale": [1, 1], "z": 0 },
            "scripts": [{ "component": component, "props": props }],
        }],
    })
    .to_string()
}

/// A start of the game with its saves in the folder of a user, after one frame.
fn start_in(user_folder: &Path, component: &str, props: &Value) -> App {
    let mut app = build(component, props);
    let target = StorageTarget::Folders {
        data: user_folder.to_owned(),
    };
    app.insert_resource(Storage::open(target, GAME));
    app.tick(DT);
    assert_eq!(script_error(&app), None);
    app
}

/// A start of the game with its saves in memory, after one frame.
fn start(component: &str) -> App {
    let mut app = build(component, &json!({}));
    app.tick(DT);
    app
}

fn finish(app: &mut App) {
    app.world.get_resource_mut::<Storage>().unwrap().finish();
}

/// The values that a script reported in the name of an entity, after `label`.
fn report(app: &App, label: &str) -> Value {
    let prefix = format!("{label} ");
    let entities = app.world.entities().into_iter();
    let mut names = entities.filter_map(|entity| app.world.get_component::<Name>(entity));
    let json = names.find_map(|name| name.0.strip_prefix(&prefix));
    serde_json::from_str(json.unwrap_or_else(|| panic!("no report {label}"))).unwrap()
}

fn script_error(app: &App) -> Option<String> {
    let runtime = app.world.get_resource::<ScriptRuntime>().unwrap();
    runtime.first_error().map(str::to_owned)
}

#[test]
fn a_script_loads_the_data_that_the_last_run_saved() {
    let user_folder = tempfile::tempdir().unwrap();
    let mut first = start_in(user_folder.path(), "SaveLevel", &json!({ "level": 4 }));
    finish(&mut first);
    drop(first);

    let second = start_in(user_folder.path(), "ReadSave", &json!({}));

    assert_eq!(
        report(&second, "save"),
        json!({
            "state": { "state": "loaded" },
            "data": { "level": 4, "times": [81.2] },
            "slots": ["main"],
        })
    );
}

#[test]
fn a_load_after_a_save_in_one_step_gives_a_copy_of_the_new_value() {
    let app = start("SameStep");

    assert_eq!(
        report(&app, "same step"),
        json!({
            "defaults": { "level": 1, "times": [] },
            "state": { "state": "saving" },
            "data": { "level": 2, "times": [9] },
            "slots": ["main"],
        })
    );
}

#[test]
fn a_save_file_lists_the_slots_that_have_data() {
    let mut app = start("SaveSlots");
    app.tick(DT);
    app.tick(DT);
    assert_eq!(script_error(&app), None);

    assert_eq!(report(&app, "saved"), json!(["ana", "pip", "zoe"]));
    assert_eq!(
        report(&app, "deleted"),
        json!({ "slots": ["ana", "zoe"], "state": { "state": "new" }, "level": 1 })
    );
    assert_eq!(
        report(&app, "later"),
        json!({ "name": ["progress", "zoe"], "slots": ["ana", "zoe"], "level": 3 })
    );
}

#[test]
fn a_new_slot_is_saving_and_then_saved() {
    let user_folder = tempfile::tempdir().unwrap();
    let mut app = start_in(user_folder.path(), "WatchState", &json!({ "level": 4 }));
    finish(&mut app);
    app.tick(DT);

    let states = json!([{ "state": "new" }, { "state": "saving" }, { "state": "saved" }]);
    assert_eq!(
        report(&app, "states 2"),
        json!({ "states": states, "data": { "level": 4, "times": [] }, "slots": ["main"] })
    );
}

/// The state and the level that a script gets when the user folder has these files of the slot.
fn load_files(files: &[(&str, &str)]) -> Value {
    let user_folder = tempfile::tempdir().unwrap();
    let saves = user_folder.path().join("phi/games").join(GAME);
    let slot = saves.join("saves/progress");
    std::fs::create_dir_all(&slot).unwrap();
    for (name, text) in files {
        std::fs::write(slot.join(name), text).unwrap();
    }
    let app = start_in(user_folder.path(), "ReadSave", &json!({}));
    report(&app, "save")
}

const LEVEL_6: &str = r#"{ "phi_save": 1, "version": 1, "data": { "level": 6, "times": [] } }"#;

#[test]
fn a_damaged_save_loads_its_backup_or_gives_the_defaults_with_the_state_recovered() {
    let with_backup = load_files(&[("main.json", "damaged"), ("main.bak.json", LEVEL_6)]);
    let no_backup = load_files(&[("main.json", "damaged")]);

    assert_eq!(
        with_backup,
        json!({
            "state": { "state": "loaded" },
            "data": { "level": 6, "times": [] },
            "slots": ["main"],
        })
    );
    assert_eq!(
        no_backup,
        json!({
            "state": { "state": "recovered" },
            "data": { "level": 1, "times": [] },
            "slots": ["main"],
        })
    );
}

#[test]
fn a_save_from_a_newer_game_or_a_newer_phi_gives_the_defaults_with_the_state_newer() {
    let expected = json!({
        "state": { "state": "newer" },
        "data": { "level": 1, "times": [] },
        "slots": ["main"],
    });
    for save in [
        r#"{ "phi_save": 1, "version": 2, "data": { "stage": "6" } }"#,
        r#"{ "phi_save": 2, "version": 1, "data": { "level": 6, "times": [] } }"#,
    ] {
        assert_eq!(load_files(&[("main.json", save)]), expected, "{save}");
    }
}

#[test]
fn a_save_that_the_disk_refuses_stays_in_memory_with_the_state_failed() {
    let mut app = build("WatchState", &json!({ "level": 4 }));
    app.insert_resource(Storage::open(StorageTarget::NoUserFolder, GAME));
    app.tick(DT);
    app.tick(DT);

    let reason = "cannot save saves/progress/main: Phi cannot find the home folder of the user, \
                  so the save goes away when the game closes";
    let seen = report(&app, "states 2");
    assert_eq!(
        seen["states"][2],
        json!({ "state": "failed", "reason": reason })
    );
    assert_eq!(seen["data"]["level"], json!(4));
}

#[test]
fn a_game_cannot_save_over_a_save_from_a_newer_version() {
    let user_folder = tempfile::tempdir().unwrap();
    let slot = user_folder
        .path()
        .join("phi/games")
        .join(GAME)
        .join("saves/progress");
    std::fs::create_dir_all(&slot).unwrap();
    let newer = r#"{ "phi_save": 1, "version": 2, "data": { "stage": "6" } }"#;
    std::fs::write(slot.join("main.json"), newer).unwrap();

    let mut app = start_in(user_folder.path(), "WatchState", &json!({ "level": 4 }));
    app.tick(DT);
    finish(&mut app);

    let seen = report(&app, "states 2");
    let state = json!({ "state": "newer" });
    assert_eq!(seen["states"], json!([state, state, state]));
    assert_eq!(seen["data"]["level"], json!(1), "the defaults");
    assert_eq!(script_error(&app), None);
    assert_eq!(
        std::fs::read_to_string(slot.join("main.json")).unwrap(),
        newer
    );
}

/// The entities of a failed step reach Rust in a later step. Without its saves, a coin could be
/// gone with no progress. A page has no later step, so the saves must not wait for one.
#[test]
fn a_step_that_fails_keeps_its_saves_and_deletes() {
    for (in_rust, text) in [
        (false, "This step fails."),
        (true, "invalid runtime command payload"),
    ] {
        let mut app = build("FailedStep", &json!({ "inRust": in_rust }));
        app.tick(DT);
        assert_eq!(script_error(&app), None);
        app.tick(DT);

        let error = script_error(&app).expect("the second step fails");
        assert!(error.contains(text), "{error}");
        assert_eq!(stored_data(&app), [r#"{"level":3,"times":[]}"#]);
        app.tick(DT);
        assert_eq!(
            report(&app, "after a failed step"),
            json!({ "data": { "level": 3, "times": [] }, "slots": ["main"] })
        );
    }
}

/// The JSON text of each slot in the store.
fn stored_data(app: &App) -> Vec<String> {
    let storage = app.world.get_resource::<Storage>().unwrap();
    let slots = storage.slots().map(|(id, _)| storage.load(id).unwrap());
    slots
        .map(|save| match save {
            LoadedSave::Good(save) => save.data.get().to_owned(),
            other => panic!("{other:?}"),
        })
        .collect()
}

#[test]
fn save_file_calls_before_the_first_step_give_an_error_and_save_nothing() {
    let app = start("EarlySave");

    let error = "Error: Use SaveFile during a game step, such as in onStart().";
    assert_eq!(
        report(&app, "early"),
        json!([error, error, error, error, error])
    );
    assert_eq!(report(&app, "level"), json!(1));
}

/// An `await` and a timer run a script between two steps, where Rust gets no commands from it.
#[test]
fn save_file_calls_between_two_steps_give_an_error_and_save_nothing() {
    let mut app = start("SaveBetweenSteps");
    app.tick(DT);
    app.tick(DT);
    assert_eq!(script_error(&app), None);

    let error = "Error: Use SaveFile during a game step, such as in onStart().";
    assert_eq!(
        report(&app, "between"),
        json!({ "errors": [error, error, error, error, error], "level": 1 })
    );
}

#[test]
fn a_script_gets_the_reason_why_phi_could_not_look_for_its_saves() {
    let user_folder = tempfile::tempdir().unwrap();
    let saves = user_folder
        .path()
        .join("phi/games")
        .join(GAME)
        .join("saves");
    std::fs::create_dir_all(&saves).unwrap();
    std::fs::write(saves.join("progress"), "a file of the player").unwrap();

    let mut app = start_in(user_folder.path(), "WatchState", &json!({ "level": 4 }));
    app.tick(DT);

    let reason = "Phi cannot list the folder saves/progress (not a directory). Move the file \
                  with this name to a different folder, then start the game again";
    let state = json!({ "state": "failed", "reason": reason });
    let seen = report(&app, "states 2");
    assert_eq!(seen["states"], json!([state, state, state]));
    assert_eq!(
        seen["data"]["level"],
        json!(1),
        "the store refused the save"
    );
    assert_eq!(script_error(&app), None);
}

#[test]
fn bad_names_and_versions_give_an_error_at_the_call() {
    let app = start("SaveMessages");

    assert_eq!(
        report(&app, "names"),
        json!([
            "Error: SaveFile.define needs a name with letters, digits, - and _, such as \
             'progress'. It got 'my save'.",
            "Error: SaveFile.define cannot use the name 'nul', because it is the name of a device \
             on Windows. Use a different name, such as 'progress'.",
            "Error: SaveFile.define needs a name with at most 64 characters. It got 65 \
             characters.",
            "Error: The save name 'Progress' differs from 'progress' only in upper and lower \
             case. Use 'progress' or a different name.",
            "Error: SaveFile.define got the name 'any' two times with different options. Define \
             it in one module, and import it from there.",
            "Error: SaveFile.define got the name 'any' two times with different options. Define \
             it in one module, and import it from there.",
            "no error",
            "Error: SaveFile.slot needs a name with letters, digits, - and _, such as 'pip'. It \
             got 'pip/2'.",
        ])
    );
    assert_eq!(
        report(&app, "versions"),
        json!([
            "RangeError: SaveFile 'one' needs a version of 1 or more. It got 0.",
            "RangeError: SaveFile 'one' needs a whole number as its version, such as 1. It got \
             1.5.",
            "RangeError: SaveFile 'one' needs a whole number as its version, such as 1. It got \
             4294967296.",
            "Error: SaveFile 'one' cannot have the default level. NaN is not JSON.",
        ])
    );
    assert_eq!(
        report(&app, "case"),
        json!({
            "slotName": "main",
            "error": "Error: The save name 'Pip' differs from 'pip' only in upper and lower \
                      case. Use 'pip' or a different name.",
        })
    );
}

#[test]
fn bad_options_give_an_error_at_the_call() {
    let app = start("SaveMessages");

    let define = "TypeError: SaveFile.define";
    let example = "{ version: 1, defaults: { level: 1 } }";
    assert_eq!(
        report(&app, "options"),
        json!([
            format!("{define} needs options, such as {example}. It got undefined."),
            format!("{define} does not know the option 'default'. Did you mean 'defaults'?"),
            format!("{define} does not know the option 'slots'. Use an option such as {example}."),
            "TypeError: SaveFile 'one' cannot have the default undefined. It needs an object, \
             such as { level: 1 }.",
        ])
    );
}

#[test]
fn a_value_that_json_cannot_keep_gives_an_error_at_the_save() {
    let app = start("SaveMessages");

    let plain = "a save keeps only plain objects and arrays, such as { x: 1, y: 2 }.";
    let expected = [
        "level. NaN is not JSON.",
        "times[1]. Infinity is not JSON.",
        "name. undefined is not JSON. Use null, or leave the field out.",
        "[\"best time\"]. undefined is not JSON. Use null, or leave the field out.",
        "jump. A function is not JSON.",
        "id. A symbol is not JSON.",
        "coins. 10n is not JSON. Use a number or a text.",
        "self. It contains itself, and JSON cannot keep that.",
        &format!("when. It is a Date object, and {plain}"),
        &format!("items. It is a Map object, and {plain}"),
        "[1]. undefined is not JSON. Use null, or leave the field out.",
    ];
    let start = "SaveFile 'any' slot 'main' cannot save";
    let mut errors: Vec<_> = expected
        .iter()
        .map(|end| format!("Error: {start} {end}"))
        .collect();
    let object = "It needs an object, such as { level: 1 }.";
    errors.extend(["5", "null"].map(|value| format!("TypeError: {start} {value}. {object}")));
    assert_eq!(report(&app, "values"), json!(errors));
}

#[test]
fn half_of_a_character_gives_an_error_at_the_save() {
    let app = start("SaveMessages");

    let start = "Error: SaveFile 'any' slot 'main' cannot save";
    let cut = "Cut it with `Array.from(name).slice(0, 8).join('')`.";
    assert_eq!(
        report(&app, "halves"),
        json!([
            format!("{start} name. It ends in the middle of a character. {cut}"),
            format!("{start} name. It has half of a character. {cut}"),
            format!("{start} the key scores[\"\\ud83d\"]. It has half of a character. {cut}"),
            "no error",
        ])
    );
}

#[test]
fn data_that_is_too_deep_or_too_large_gives_an_error_at_the_save() {
    let app = start("SaveMessages");

    let sizes = report(&app, "sizes");
    let start = "RangeError: SaveFile 'any' slot 'main' cannot save";
    assert_eq!(sizes[0], json!("no error"));
    let path = vec!["a"; 100].join(".");
    let deep = format!("{start} {path}. The data has more than 100 levels.");
    assert_eq!(sizes[1], json!(deep));
    assert_eq!(sizes[2], json!("no error"));
    let limit = "A slot has at most 1048576 bytes.";
    assert_eq!(
        sizes[3],
        json!(format!("{start} 1048577 bytes of JSON. {limit}"))
    );
    assert_eq!(
        sizes[4],
        json!(format!("{start} 1200011 bytes of JSON. {limit}"))
    );
}

/// A delete leaves the folder of the save, and Windows and macOS would use it for both names.
#[test]
fn a_save_name_that_differs_from_an_empty_save_folder_only_in_case_is_an_error() {
    let user_folder = tempfile::tempdir().unwrap();
    let saves = user_folder.path().join("phi/games").join(GAME);
    std::fs::create_dir_all(saves.join("saves/Progress")).unwrap();
    let mut app = build("SaveLevel", &json!({ "level": 4 }));
    let target = StorageTarget::Folders {
        data: user_folder.path().to_owned(),
    };
    app.insert_resource(Storage::open(target, GAME));

    app.tick(DT);

    let error = script_error(&app).expect("the save has the name of a different save");
    let text = "component step error: Error: The save name 'progress' differs from 'Progress' \
                only in upper and lower case. Use 'Progress' or a different name.";
    assert!(error.contains(text), "{error}");
}

/// A script that adds 1 to the level of its save when it starts. The text of its report makes
/// the file different.
fn add_level(label: &str) -> String {
    let sdk = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../sdk");
    let sdk = sdk.canonicalize().unwrap();
    let module = |name: &str| format!("{:?}", sdk.join(name).join("index.ts"));
    format!(
        "import {{ SaveFile }} from {save};
import {{ Component, registerComponents }} from {scene};

const file = SaveFile.define('progress', {{ version: 1, defaults: {{ level: 1 }} }});

class AddLevel extends Component {{
  onStart() {{
    file.save({{ level: file.load().level + 1 }});
    this.scene.spawn({{ name: `{label} ${{file.load().level}}` }});
  }}
}}

registerComponents({{ AddLevel }});
",
        save = module("save"),
        scene = module("scene"),
    )
}

#[test]
fn the_data_stays_when_the_scripts_load_again() {
    let folder = tempfile::tempdir().unwrap();
    let entry = folder.path().join("scripts/index.ts");
    for name in ["scenes", "scripts"] {
        std::fs::create_dir(folder.path().join(name)).unwrap();
    }
    let toml = format!("{}scripts_entry = 'scripts/index.ts'\n", manifest());
    std::fs::write(folder.path().join("phi.toml"), toml).unwrap();
    let main = scene("AddLevel", &json!({}));
    std::fs::write(folder.path().join("scenes/main.scn"), main).unwrap();
    std::fs::write(&entry, add_level("first")).unwrap();
    let project = LoadedProject::load(folder.path()).unwrap();
    let mut app = project.build_app(true).unwrap();
    app.tick(DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(report(&app, "first"), json!(2));

    std::fs::write(&entry, add_level("second")).unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let loads = |app: &App| {
        app.world
            .get_resource::<ScriptRuntime>()
            .unwrap()
            .reload_count
    };
    let start = loads(&app);
    while loads(&app) == start {
        assert!(Instant::now() < deadline, "the scripts did not load again");
        app.tick(DT);
        std::thread::sleep(Duration::from_millis(10));
    }
    app.tick(DT);

    assert_eq!(script_error(&app), None);
    assert_eq!(report(&app, "second"), json!(3));
}
