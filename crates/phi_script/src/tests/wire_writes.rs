//! Script writes to entity data go through the command bus, so a refused write reaches the
//! scripts as a command error.

use phi_core::{Entity, Transform2D, World};
use phi_scene::{
    RenderTextureSize, RenderTextures, SceneError, Sprite2D, TextureCamera2D, TextureCamera3D,
    ViewLayer, ViewLayerNames,
};
use serde_json::json;

use crate::command_error::CommandError;
use crate::entity_write::EntityWrite;
use crate::wire_render_data::WireRenderData;
use crate::wire_transforms::WireTransform2D;

fn dead_entity(world: &mut World) -> Entity {
    let entity = world.spawn();
    world.despawn(entity);
    entity
}

fn assert_entity_not_found(result: Result<(), CommandError>, entity: Entity) {
    let error = result.expect_err("a write to a dead entity must fail");
    assert!(
        matches!(error, CommandError::Mutation(SceneError::EntityNotFound(id)) if id == entity.to_u64()),
        "{error}"
    );
}

#[test]
fn a_render_write_to_a_dead_entity_gives_the_command_error() {
    let mut world = World::new();
    let entity = dead_entity(&mut world);
    let render: WireRenderData = serde_json::from_value(json!({
        "sprite2d": { "color": [1, 1, 1, 1], "emissive": 1, "shape": "quad", "visible": true },
        "point_light": {
            "color": [1, 1, 1, 1], "intensity": 1, "radius": 2, "shadows": false,
            "shadow_depth_bias": 0, "shadow_normal_bias": 0
        },
        "spot_light": {
            "color": [1, 1, 1, 1], "intensity": 1, "range": 2, "inner_angle": 0.25,
            "outer_angle": 0.5
        }
    }))
    .unwrap();
    let transform: WireTransform2D = serde_json::from_value(json!({
        "x": 1, "y": 2, "rotation": 0, "scale_x": 1, "scale_y": 1, "z": 0
    }))
    .unwrap();

    let write = EntityWrite {
        transform2d: Some(transform),
        render,
        ..Default::default()
    };

    assert_entity_not_found(write.apply(&mut world, entity, 1).map(|_| ()), entity);
}

#[test]
fn a_refused_view_writes_no_other_field_of_the_same_write() {
    let mut world = World::new();
    world.insert_resource(ViewLayerNames::new(vec!["portal".to_owned()]).unwrap());
    let size = RenderTextureSize::Pixels(4, 4);
    world.insert_resource(RenderTextures::new([("view".to_owned(), size)].into()).unwrap());
    let entity = world.spawn();
    for (field, value) in [
        ("view_layer", json!("ghost")),
        ("texture_camera2d", json!({ "target": "missing" })),
        ("texture_camera3d", json!({ "target": "missing" })),
    ] {
        let mut render = json!({
            "sprite2d": { "color": [1, 1, 1, 1], "emissive": 1, "shape": "quad", "visible": true }
        });
        render[field] = value;
        let render: WireRenderData = serde_json::from_value(render).unwrap();
        let transform: WireTransform2D = serde_json::from_value(json!({
            "x": 1, "y": 2, "rotation": 0, "scale_x": 1, "scale_y": 1, "z": 0
        }))
        .unwrap();

        let write = EntityWrite {
            transform2d: Some(transform),
            render,
            ..Default::default()
        };

        let error = write.apply(&mut world, entity, 1).unwrap_err();

        assert!(
            matches!(error, CommandError::Mutation(_)),
            "{field}: {error}"
        );
        assert!(world.get_component::<Sprite2D>(entity).is_none(), "{field}");
        assert!(
            world.get_component::<Transform2D>(entity).is_none(),
            "{field}"
        );
        assert!(
            world.get_component::<ViewLayer>(entity).is_none(),
            "{field}"
        );
        assert!(
            world.get_component::<TextureCamera2D>(entity).is_none(),
            "{field}"
        );
        assert!(
            world.get_component::<TextureCamera3D>(entity).is_none(),
            "{field}"
        );
    }
}
