use std::collections::HashMap;
use std::path::Path;

use phi_core::{EntityHashMap, World};
use phi_storage::{Storage, StorageTarget};
use serde_json::{json, Value};

use crate::bridge::{apply_runtime_commands, CommandEffects, RuntimeCommand};
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;

/// Applies the wire commands, and gives the texts of the errors.
pub(super) fn apply(world: &mut World, commands: Value) -> Vec<String> {
    let commands: Vec<RuntimeCommand> = serde_json::from_value(commands).unwrap();
    apply_runtime_commands(
        world,
        &mut HashMap::new(),
        &mut EntityHashMap::default(),
        &mut Vec::new(),
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        commands,
    )
    .iter()
    .map(ToString::to_string)
    .collect()
}

fn write(file: &str, slot: &str, data: &str) -> Value {
    json!({ "op": "write_save", "file": file, "slot": slot, "version": 1, "data": data })
}

/// The slots with the text of their data.
fn slots(world: &World) -> Vec<(String, String)> {
    let storage = world.get_resource::<Storage>().unwrap();
    storage
        .slots()
        .map(|(id, _)| (id.to_string(), format!("{:?}", storage.load(id).unwrap())))
        .collect()
}

#[test]
fn rust_refuses_a_bad_name_and_data_that_is_not_json_from_the_wire() {
    let mut world = World::new();
    let errors = apply(
        &mut world,
        json!([
            write("../other", "main", "{}"),
            write("progress", "", "{}"),
            write("progress", "main", "{ level: 1 }"),
            { "op": "delete_save", "file": "nul", "slot": "main" },
            write("progress", "main", "{\"level\":1}"),
            write("Progress", "main", "{}"),
        ]),
    );
    assert_eq!(errors.len(), 5, "{errors:?}");
    for error in &errors {
        assert!(
            error.starts_with("the scripts cannot change a save: "),
            "{error}"
        );
    }
    let slots = slots(&world);
    assert_eq!(slots.len(), 1, "{slots:?}");
    assert_eq!(slots[0].0, "saves/progress/main");
}

#[test]
fn a_save_that_the_store_protects_is_no_script_error() {
    let folder = tempfile::tempdir().unwrap();
    let slot = |folder: &Path| folder.join("phi/games/Game/saves/progress");
    std::fs::create_dir_all(slot(folder.path())).unwrap();
    let file = slot(folder.path()).join("main.json");
    let newer = r#"{ "phi_save": 2, "version": 1, "data": {} }"#;
    std::fs::write(&file, newer).unwrap();
    let mut world = World::new();
    let target = StorageTarget::Folders {
        config: folder.path().to_owned(),
        data: folder.path().to_owned(),
    };
    world.insert_resource(Storage::open(target, "Game"));

    let errors = apply(&mut world, json!([write("progress", "main", "{}")]));

    assert_eq!(errors, [""; 0]);
    world.get_resource_mut::<Storage>().unwrap().finish();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), newer);
}
