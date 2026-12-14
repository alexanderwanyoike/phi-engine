//! Tests how Rust checks and applies the interface commands of the scripts.

use std::collections::HashMap;

use phi_core::{Entity, EntityHashMap, World};
use phi_scene::Camera2D;
use phi_ui::{ElementId, ElementProps, UiTree, UiViewport};
use serde_json::{json, Value};

use crate::bridge::apply_runtime_commands;
use crate::protocol::decode_commands;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;

/// The world and the maps that the commands of one session change.
#[derive(Default)]
struct Bridge {
    world: World,
    js_to_world: HashMap<i64, Entity>,
    world_to_js: EntityHashMap<i64>,
    spawned: Vec<Entity>,
    ui: ScriptUi,
    sounds: ScriptSounds,
}

impl Bridge {
    /// Applies the commands, and gives the text of each error.
    fn apply(&mut self, commands: Value) -> Vec<String> {
        let commands = decode_commands(&commands.to_string()).expect("the commands decode");
        apply_runtime_commands(
            &mut self.world,
            &mut self.js_to_world,
            &mut self.world_to_js,
            &mut self.spawned,
            crate::bridge::CommandEffects {
                ui: &mut self.ui,
                transforms: &mut TransformSync::default(),
                sounds: &mut self.sounds,
            },
            commands,
        )
        .iter()
        .map(ToString::to_string)
        .collect()
    }

    fn tree(&self) -> &UiTree {
        self.world.get_resource::<UiTree>().expect("a tree")
    }

    fn text(&self, id: u32) -> Option<&str> {
        match &self.tree().get(ElementId(id))?.props {
            ElementProps::Text(text) => Some(&text.content),
            _ => None,
        }
    }
}

fn layer(id: u32) -> Value {
    json!({
        "op": "ui_create", "id": id, "parent": null, "owner": 1, "kind": "layer",
        "props": { "anchor": "top-left", "offset": [32, 32], "order": 0, "modal": false, "visible": true },
    })
}

fn text(id: u32, parent: u32, content: &str) -> Value {
    json!({
        "op": "ui_create", "id": id, "parent": parent, "owner": 1, "kind": "text",
        "props": { "text": content, "size": "body", "color": [0.95, 0.93, 0.9, 1] },
    })
}

fn spacer(id: u32, parent: u32) -> Value {
    json!({
        "op": "ui_create", "id": id, "parent": parent, "owner": 1, "kind": "spacer",
        "props": { "size": 8, "grow": false },
    })
}

fn set_text(id: u32, content: &str) -> Value {
    json!({ "op": "ui_update", "id": id, "props": { "text": content } })
}

#[test]
fn the_scripts_make_change_and_remove_elements() {
    let mut bridge = Bridge::default();
    let errors = bridge.apply(json!([
        layer(1),
        text(2, 1, "Night 1 of 3"),
        set_text(2, "Night 2 of 3"),
    ]));
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(bridge.text(2), Some("Night 2 of 3"));

    assert_eq!(
        bridge.apply(json!([{ "op": "ui_remove", "id": 1 }])),
        Vec::<String>::new()
    );
    assert!(bridge.tree().get(ElementId(1)).is_none());
    assert!(
        bridge.tree().get(ElementId(2)).is_none(),
        "the child is also gone"
    );
}

/// Each wrong command, and a part of the error that it must give.
fn wrong_commands() -> Vec<(Value, &'static str)> {
    vec![
        (
            json!({ "op": "ui_create", "id": 3, "parent": 1, "owner": 1, "kind": "buton", "props": {} }),
            "unknown variant `buton`",
        ),
        (
            json!({
                "op": "ui_create", "id": 3, "parent": 1, "owner": 1, "kind": "text",
                "props": { "text": "Oil", "size": "body", "color": [1, 1, 1, 1], "colour": [1, 1, 1, 1] },
            }),
            "unknown field `colour`",
        ),
        (
            json!({
                "op": "ui_create", "id": 3, "parent": 1, "owner": 1, "kind": "text",
                "props": { "text": "Oil", "size": "body" },
            }),
            "missing field `color`",
        ),
        (text(3, 9, "Oil"), "its parent 9 does not exist"),
        (
            json!({ "op": "ui_update", "id": 2, "props": { "value": 0.5 } }),
            "unknown field `value`",
        ),
        (
            json!({ "op": "ui_update", "id": 2, "props": { "text": null } }),
            "invalid type: null",
        ),
        (set_text(9, "Oil"), "element 9 does not exist"),
        (
            json!({ "op": "ui_remove", "id": 9 }),
            "element 9 does not exist",
        ),
    ]
}

#[test]
fn a_wrong_command_gives_a_clear_error_and_the_other_commands_of_the_step_apply() {
    for (wrong, expected) in wrong_commands() {
        let mut bridge = Bridge::default();
        let errors = bridge.apply(json!([
            layer(1),
            text(2, 1, "Night 1 of 3"),
            wrong,
            set_text(2, "Night 2 of 3"),
            { "op": "set_camera_2d", "x": 3.0, "y": 4.0 },
        ]));

        assert_eq!(errors.len(), 1, "{wrong}: {errors:?}");
        assert!(errors[0].contains(expected), "{wrong}: {}", errors[0]);
        assert_eq!(bridge.text(2), Some("Night 2 of 3"), "{wrong}");
        assert!(bridge.tree().get(ElementId(3)).is_none(), "{wrong}");
        let camera = bridge.world.get_resource::<Camera2D>().unwrap();
        assert_eq!(camera.position.x, 3.0, "{wrong}");
    }
}

#[test]
fn an_element_over_the_limit_gives_an_error_and_the_other_commands_apply() {
    let mut bridge = Bridge::default();
    let mut commands = vec![layer(1), text(2, 1, "Night 1 of 3")];
    let limit = u32::try_from(UiTree::MAX_ELEMENTS).unwrap();
    commands.extend((3..=limit + 1).map(|id| spacer(id, 1)));
    commands.push(set_text(2, "Night 2 of 3"));

    let errors = bridge.apply(Value::Array(commands));

    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("limit of 4096 elements"),
        "{}",
        errors[0]
    );
    assert_eq!(bridge.text(2), Some("Night 2 of 3"));
}

#[test]
fn the_text_scale_command_sets_a_scale_from_1_to_2_and_refuses_other_scales() {
    let mut bridge = Bridge::default();

    let errors = bridge.apply(json!([
        { "op": "set_text_scale", "scale": 1.5 },
        { "op": "set_text_scale", "scale": 2.5 },
    ]));

    assert_eq!(errors, ["the text scale must be from 1 to 2, not 2.5"]);
    let viewport = bridge.world.get_resource::<UiViewport>().unwrap();
    assert_eq!(viewport.text_scale, 1.5);
}

#[test]
fn interface_images_use_named_sources_and_reject_invalid_updates() {
    use phi_scene::{RenderTextureSize, RenderTextures};

    let mut bridge = Bridge::default();
    bridge.world.insert_resource(
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(64, 32))].into())
            .unwrap(),
    );
    let create = |id, source| {
        json!({
            "op": "ui_create", "id": id, "parent": 1, "owner": 1, "kind": "image",
            "props": {"source":source,"width":120,"height":60,"tint":[1,1,1,1]},
        })
    };
    let errors = bridge.apply(json!([
        layer(1),
        create(2, json!({"render_texture":"map"})),
        create(3, json!("assets/icon.png")),
    ]));
    assert!(errors.is_empty(), "{errors:?}");
    for id in [2, 3] {
        assert_eq!(
            bridge
                .tree()
                .get(ElementId(id))
                .unwrap()
                .props
                .kind()
                .to_string(),
            "image"
        );
    }
    let old = bridge.tree().get(ElementId(2)).unwrap().props.clone();
    for (changes, expected) in [
        (json!({"source":{"render_texture":"missing"}}), "missing"),
        (json!({"source":"assets/icon.wav"}), "icon.wav"),
        (json!({"width":0}), "positive"),
    ] {
        let errors = bridge.apply(json!([{"op":"ui_update","id":2,"props":changes}]));
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains(expected), "{errors:?}");
        assert_eq!(bridge.tree().get(ElementId(2)).unwrap().props, old);
    }
    assert!(bridge
        .apply(json!([{"op":"ui_update","id":2,"props":{"tint":[0.5,0.5,0.5,1]}}]))
        .is_empty());
    assert_ne!(bridge.tree().get(ElementId(2)).unwrap().props, old);
}
