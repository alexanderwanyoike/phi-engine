use phi_core::{Entity, World};

use super::dimension::{has_body, physics_dimension, PhysicsDimension};
use crate::{
    Body, BodyKind, CharacterBody, ChildOf, ClipPose, InterpolatedPose2D, InterpolatedPose3D, Joint,
};

/// Root 2D physics bodies, including ones that scripts can change to a moving kind.
pub fn has_root_body_2d(world: &World, entity: Entity) -> bool {
    has_root_body(world, entity, PhysicsDimension::Two)
}

/// Root 3D physics bodies, including ones that scripts can change to a moving kind.
pub fn has_root_body_3d(world: &World, entity: Entity) -> bool {
    has_root_body(world, entity, PhysicsDimension::Three)
}

/// The 2D bodies that the physics plugin interpolates: root bodies and joined bodies.
pub fn has_interpolated_body_2d(world: &World, entity: Entity) -> bool {
    is_free(world, entity) && can_render_interpolated_body_2d(world, entity)
}

/// The 3D bodies that the physics plugin interpolates: root bodies and joined bodies.
pub fn has_interpolated_body_3d(world: &World, entity: Entity) -> bool {
    is_free(world, entity) && can_render_interpolated_body_3d(world, entity)
}

/// A bone that another system poses, with a clip pose and no body, such as a free bone of cloth.
/// Its owner writes its pose history, and the transform pass blends it.
pub fn has_owned_pose_history_3d(world: &World, entity: Entity) -> bool {
    world.get_component::<ClipPose>(entity).is_some() && !has_body(world, entity)
}

pub(crate) fn can_render_interpolated_body_3d(world: &World, entity: Entity) -> bool {
    has_moving_body(world, entity, PhysicsDimension::Three)
}

pub(crate) fn can_render_interpolated_body_2d(world: &World, entity: Entity) -> bool {
    has_moving_body(world, entity, PhysicsDimension::Two)
}

/// The 2D bodies that a script or a command can teleport.
pub(crate) fn can_teleport_2d(world: &World, entity: Entity) -> bool {
    has_own_motion(world, entity) && can_render_interpolated_body_2d(world, entity)
}

/// The 3D bodies that a script or a command can teleport.
pub(crate) fn can_teleport_3d(world: &World, entity: Entity) -> bool {
    has_own_motion(world, entity) && can_render_interpolated_body_3d(world, entity)
}

/// Removes the pose history of a body that no longer moves, so that the picture shows its transform.
pub(crate) fn remove_unused_poses(world: &mut World, entity: Entity) {
    if !has_interpolated_body_2d(world, entity) {
        world.remove_component::<InterpolatedPose2D>(entity);
    }
    if !has_interpolated_body_3d(world, entity) && !has_owned_pose_history_3d(world, entity) {
        world.remove_component::<InterpolatedPose3D>(entity);
    }
}

fn has_root_body(world: &World, entity: Entity, dimension: PhysicsDimension) -> bool {
    is_root(world, entity)
        && has_body(world, entity)
        && physics_dimension(world, entity) == Some(dimension)
}

fn is_root(world: &World, entity: Entity) -> bool {
    world.get_component::<ChildOf>(entity).is_none()
}

/// A body that the physics moves on its own: a root body, a limp part of a rig, or a dynamic body
/// on an enabled joint. The pose history of a body with a parent is local, so the parent blends
/// first.
fn is_free(world: &World, entity: Entity) -> bool {
    is_root(world, entity)
        || world.get_component::<ClipPose>(entity).is_some()
        || (world
            .get_component::<Body>(entity)
            .is_some_and(|body| body.kind == BodyKind::Dynamic)
            && world
                .get_component::<Joint>(entity)
                .is_some_and(|joint| joint.enabled))
}

/// A character does not go with its parent, so it has its own motion also without a pose history.
/// `InterpolationHistory.canReset()` of the SDK has the same rule, for an error at the script call.
fn has_own_motion(world: &World, entity: Entity) -> bool {
    is_free(world, entity) || world.get_component::<CharacterBody>(entity).is_some()
}

fn has_moving_body(world: &World, entity: Entity, dimension: PhysicsDimension) -> bool {
    let moves = world
        .get_component::<Body>(entity)
        .is_some_and(|body| body.kind != BodyKind::Static)
        || world.get_component::<CharacterBody>(entity).is_some();
    moves && physics_dimension(world, entity) == Some(dimension)
}

#[cfg(test)]
mod tests {
    use phi_core::{Transform2D, Transform3D, Vec3};

    use super::*;
    use crate::{set_parent, JointKind, KeepTransform};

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

    /// A child 2D body below a kinematic 2D body.
    fn child_2d(kind: BodyKind, joint: Option<Joint>) -> (World, Entity) {
        let mut world = World::new();
        let parent = world.spawn();
        world.insert_component(parent, Transform2D::default());
        world.insert_component(parent, body(BodyKind::Kinematic));
        let child = world.spawn();
        world.insert_component(child, Transform2D::default());
        world.insert_component(child, body(kind));
        if let Some(joint) = joint {
            world.insert_component(child, joint);
        }
        set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
        (world, child)
    }

    #[test]
    fn a_dynamic_2d_body_with_a_parent_has_a_pose_history_only_on_an_enabled_joint() {
        let cases = [
            (BodyKind::Dynamic, Some(joint(true)), true),
            (BodyKind::Dynamic, Some(joint(false)), false),
            (BodyKind::Dynamic, None, false),
            (BodyKind::Kinematic, Some(joint(true)), false),
        ];
        for (kind, joint, expected) in cases {
            let (world, child) = child_2d(kind, joint);
            assert_eq!(
                has_interpolated_body_2d(&world, child),
                expected,
                "{kind:?} {joint:?}"
            );
            assert!(!has_interpolated_body_3d(&world, child));
        }
    }

    #[test]
    fn a_dynamic_3d_body_on_an_enabled_joint_has_a_pose_history() {
        let mut world = World::new();
        let parent = world.spawn();
        world.insert_component(parent, Transform3D::default());
        world.insert_component(parent, body(BodyKind::Kinematic));
        let child = world.spawn();
        world.insert_component(child, Transform3D::default());
        world.insert_component(child, body(BodyKind::Dynamic));
        world.insert_component(child, joint(true));
        set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
        assert!(has_interpolated_body_3d(&world, child));
        assert!(!has_interpolated_body_2d(&world, child));
    }

    #[test]
    fn a_limp_part_with_no_joint_has_a_pose_history_and_can_teleport() {
        let mut world = World::new();
        let parent = world.spawn();
        world.insert_component(parent, Transform3D::default());
        let part = world.spawn();
        world.insert_component(part, Transform3D::default());
        world.insert_component(part, body(BodyKind::Dynamic));
        set_parent(&mut world, part, Some(parent), KeepTransform::Local).unwrap();
        assert!(!has_interpolated_body_3d(&world, part));
        assert!(!can_teleport_3d(&world, part));
        world.insert_component(part, ClipPose(Transform3D::default()));
        assert!(has_interpolated_body_3d(&world, part));
        assert!(can_teleport_3d(&world, part));
    }
}
