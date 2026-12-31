//! Which bodies `ResetPhysicsInterpolation` can teleport, in 2D and 3D.

use phi_core::{Entity, Transform2D, Transform3D, Vec3, World};
use phi_scene::{
    apply_scene_command, set_parent, Body, BodyKind, CharacterBody, InterpolatedPose2D,
    InterpolatedPose3D, Joint, JointKind, KeepTransform, PhysicsTeleport2D, PhysicsTeleport3D,
    SceneCommand,
};
use serde_json::json;

const DIMENSIONS: [&str; 2] = ["2D", "3D"];

fn spawn(world: &mut World, dimension: &str, parent: Option<Entity>) -> Entity {
    let entity = world.spawn();
    if dimension == "2D" {
        world.insert_component(entity, Transform2D::default());
    } else {
        world.insert_component(entity, Transform3D::default());
    }
    set_parent(world, entity, parent, KeepTransform::Local).unwrap();
    entity
}

fn body(kind: BodyKind) -> Body {
    Body {
        kind,
        ..Body::default()
    }
}

fn joint(enabled: bool) -> Joint {
    Joint {
        enabled,
        anchor: Vec3::ZERO,
        kind: JointKind::Fixed,
    }
}

fn reset(world: &mut World, entity: Entity) -> Result<(), String> {
    let id = entity.to_u64();
    apply_scene_command(world, SceneCommand::ResetPhysicsInterpolation { id })
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn is_marked(world: &World, dimension: &str, entity: Entity) -> bool {
    if dimension == "2D" {
        world.get_component::<PhysicsTeleport2D>(entity).is_some()
    } else {
        world.get_component::<PhysicsTeleport3D>(entity).is_some()
    }
}

fn has_poses(world: &World, dimension: &str, entity: Entity) -> bool {
    if dimension == "2D" {
        world.get_component::<InterpolatedPose2D>(entity).is_some()
    } else {
        world.get_component::<InterpolatedPose3D>(entity).is_some()
    }
}

/// Physics does not smooth a character below a parent, so it gets no poses.
#[test]
fn a_character_below_a_parent_can_teleport_and_gets_no_poses() {
    for dimension in DIMENSIONS {
        let mut world = World::new();
        let platform = spawn(&mut world, dimension, None);
        let hero = spawn(&mut world, dimension, Some(platform));
        world.insert_component(hero, CharacterBody::default());
        assert_eq!(reset(&mut world, hero), Ok(()), "{dimension}");
        assert!(is_marked(&world, dimension, hero), "{dimension}");
        assert!(!has_poses(&world, dimension, hero), "{dimension}");
    }
}

#[test]
fn an_edit_of_a_tool_teleports_a_character_below_a_parent() {
    for dimension in DIMENSIONS {
        let mut world = World::new();
        let platform = spawn(&mut world, dimension, None);
        let hero = spawn(&mut world, dimension, Some(platform));
        world.insert_component(hero, CharacterBody::default());
        let edit = json!({ "id": hero.to_u64(), "x": 40.0 });
        let command = SceneCommand::UpdateEntity(serde_json::from_value(edit).unwrap());
        apply_scene_command(&mut world, command).unwrap();
        assert!(is_marked(&world, dimension, hero), "{dimension}");
    }
}

#[test]
fn each_other_child_gives_an_error_that_names_the_bodies_that_can_teleport() {
    for dimension in DIMENSIONS {
        for (kind, joint) in [
            (BodyKind::Static, None),
            (BodyKind::Kinematic, None),
            (BodyKind::Kinematic, Some(joint(true))),
            (BodyKind::Dynamic, None),
            (BodyKind::Dynamic, Some(joint(false))),
        ] {
            let mut world = World::new();
            let parent = spawn(&mut world, dimension, None);
            world.insert_component(parent, body(BodyKind::Kinematic));
            let child = spawn(&mut world, dimension, Some(parent));
            world.insert_component(child, body(kind));
            if let Some(joint) = joint {
                world.insert_component(child, joint);
            }
            let expected = format!(
                "entity {} needs a moving root {dimension} body, a {dimension} character below a \
                 parent or a dynamic {dimension} body on an enabled joint to reset physics \
                 interpolation",
                child.to_u64()
            );
            assert_eq!(reset(&mut world, child), Err(expected), "{kind:?}");
            assert!(!is_marked(&world, dimension, child), "{kind:?}");
        }
    }
}

#[test]
fn a_command_that_does_not_name_a_teleport_is_a_motion() {
    for command in [
        json!({ "type": "set_parent", "id": 1, "parent": null, "keep_world": false }),
        json!({ "type": "set_world_position", "id": 1, "position": [1, 2] }),
    ] {
        let command: SceneCommand = serde_json::from_value(command).unwrap();
        let (SceneCommand::SetParent { teleport, .. }
        | SceneCommand::SetWorldPosition { teleport, .. }) = command
        else {
            panic!("{command:?}");
        };
        assert!(!teleport);
    }
}
