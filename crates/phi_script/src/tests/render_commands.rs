use std::collections::HashMap;

use phi_core::{Entity, EntityHashMap, Transform2D, World};
use phi_scene::{
    Camera2D, Hidden, Mesh3D, RenderTextureSize, RenderTextures, Sprite2D, TextureCamera3D,
    ViewLayer, ViewLayerNames, ViewLayerSelection,
};
use serde_json::json;

use crate::bridge::{apply_runtime_commands, CommandEffects, RuntimeCommand};
use crate::command_error::CommandError;
use crate::script_sounds::ScriptSounds;
use crate::script_ui::ScriptUi;
use crate::transform_sync::TransformSync;

fn apply(world: &mut World, entity: Entity, commands: Vec<RuntimeCommand>) -> Vec<CommandError> {
    apply_runtime_commands(
        world,
        &mut HashMap::from([(1, entity)]),
        &mut EntityHashMap::from_iter([(entity, 1)]),
        &mut Vec::new(),
        CommandEffects {
            ui: &mut ScriptUi::default(),
            transforms: &mut TransformSync::default(),
            sounds: &mut ScriptSounds::default(),
        },
        commands,
    )
}

#[test]
fn a_refused_view_or_texture_link_keeps_the_entity_and_other_commands_apply() {
    let mut world = World::new();
    let textures =
        RenderTextures::new([("map".to_owned(), RenderTextureSize::Pixels(64, 64))].into())
            .unwrap();
    let target = textures.get("map").unwrap().0;
    world.insert_resource(textures);
    world.insert_resource(ViewLayerNames::new(vec!["portal".to_owned()]).unwrap());
    let entity = world.spawn();
    let camera = TextureCamera3D::new(target);
    let transform = Transform2D::default();
    let sprite = Sprite2D::default();
    world.insert_component(entity, camera);
    world.insert_component(entity, transform);
    world.insert_component(entity, sprite);
    world.insert_component(entity, ViewLayer::default());
    let mesh = Mesh3D::new(phi_scene::MeshShape3D::Cube, Default::default());
    world.insert_component(entity, mesh);

    let base = json!({
        "op": "sync_entity", "id": 1,
        "transform2d": {"x": 100,"y": 100,"rotation":0,"scale_x":1,"scale_y":1,"z":0}
    });
    for (index, (field, value, expected)) in [
        ("texture_camera3d", json!({"target":"missing"}), "unknown render texture"),
        ("texture_camera3d", json!({"target":"map","layers":["missing"]}), "unknown view layer"),
        ("texture_camera3d", json!({"target":"map","near":0}), "clipping distances"),
        ("view_layer", json!("missing"), "unknown view layer"),
        ("sprite2d", json!({"color":[1,1,1,1],"emissive":1,"shape":"quad","visible":true,"image":{"wrong":"map"}}), "a texture link needs"),
        ("sprite2d", json!({"color":[1,1,1,1],"emissive":1,"shape":"quad","visible":true,"image":{"render_texture":"missing"}}), "unknown render texture"),
        ("mesh3d", json!({"shape":"cube","albedo":[1,1,1,1],"metallic":0,"roughness":1,"emissive":[0,0,0,1],"emissive_strength":0,"visible":true,"base_color_texture":{"render_texture":"missing"}}), "unknown render texture"),
    ].into_iter().enumerate() {
        let mut invalid = base.clone();
        invalid[field] = value;
        let command = serde_json::from_value(invalid).unwrap();
        let errors = apply(&mut world, entity, vec![
            command,
            RuntimeCommand::SetCamera2d { x: index as f32, y: 2.0, half_height: None, layers: None }
        ]);
        assert_eq!(errors.len(), 1, "{field}");
        assert!(errors[0].to_string().contains(expected), "{field}: {}", errors[0]);
        assert_eq!(*world.get_component::<Transform2D>(entity).unwrap(), transform);
        assert_eq!(*world.get_component::<TextureCamera3D>(entity).unwrap(), camera);
        assert_eq!(*world.get_component::<ViewLayer>(entity).unwrap(), ViewLayer::default());
        assert_eq!(*world.get_component::<Sprite2D>(entity).unwrap(), sprite);
        assert_eq!(*world.get_component::<Mesh3D>(entity).unwrap(), mesh);
        assert_eq!(world.get_resource::<Camera2D>().unwrap().position.x, index as f32);
    }
}

#[test]
fn a_refused_render_value_does_not_lose_hidden_of_the_same_command() {
    let mut world = World::new();
    let entity = world.spawn();
    for hidden in [true, false] {
        let command = json!({
            "op": "sync_entity", "id": 1, "hidden": hidden, "view_layer": "missing"
        });
        let command = serde_json::from_value(command).unwrap();

        let errors = apply(&mut world, entity, vec![command]);

        assert_eq!(errors.len(), 1);
        assert_eq!(world.get_component::<Hidden>(entity).is_some(), hidden);
    }
}

#[test]
fn a_refused_main_camera_layer_keeps_position_lens_and_mask() {
    let mut world = World::new();
    let entity = world.spawn();
    let names = ViewLayerNames::new(vec!["portal".to_owned()]).unwrap();
    let camera = Camera2D {
        layers: names
            .mask(&ViewLayerSelection::Names(vec!["portal".to_owned()]))
            .unwrap(),
        ..Default::default()
    };
    world.insert_resource(names);
    world.insert_resource(camera);
    let errors = apply(
        &mut world,
        entity,
        vec![RuntimeCommand::SetCamera2d {
            x: 100.0,
            y: 200.0,
            half_height: Some(5.0),
            layers: Some(ViewLayerSelection::Names(vec!["missing".to_owned()])),
        }],
    );
    assert_eq!(errors.len(), 1);
    assert!(errors[0].to_string().contains("unknown view layer"));
    assert_eq!(*world.get_resource::<Camera2D>().unwrap(), camera);
}
