//! The parts of the physics that differ between 2D and 3D, for 3D.

use phi_core::Color;
use phi_scene::{DebugLine3D, DebugLines, PhysicsDimension};
use rapier3d::dynamics::RigidBody;
use rapier3d::math::Vector;

use crate::PhysicsSettings;

#[path = "dim_3d/cloth_lines.rs"]
mod cloth_lines;
#[path = "dim_3d/cloth_sync.rs"]
mod cloth_sync;
#[path = "dim_3d/compound_transforms.rs"]
mod compound_transforms;
#[path = "dim_3d/drive_data.rs"]
mod drive_data;
#[path = "dim_3d/joint_data.rs"]
mod joint_data;
#[path = "dim_3d/joint_in_world.rs"]
mod joint_in_world;
#[path = "dim_3d/parent_space.rs"]
mod parent_space;
#[path = "dim_3d/rapier_math.rs"]
pub(crate) mod rapier_math;
#[path = "dim_3d/shapes.rs"]
mod shapes;

pub(crate) use cloth_lines::add_cloth_lines;
#[cfg(test)]
pub(crate) use cloth_sync::cloth_builder;
pub(crate) use cloth_sync::ClothSync;
pub(crate) use compound_transforms::{
    body_stretch, chain_transform, own_transform, relative_transform,
};
pub(crate) use drive_data::{
    carried, drive_joint, drive_lift, drive_spin, own_mass_bits, weight_turn, world_pose,
};
pub(crate) use joint_data::{
    joined_pose, limit_unit, locked_frame, own_frame, rapier_joint, widened,
};
pub(crate) use joint_in_world::{centre, joint_in_world};
pub(crate) use parent_space::ParentSpace;
pub(crate) use phi_core::{Quat as Rot, Transform3D as Transform, Vec3 as Vect};
pub(crate) use phi_scene::{
    has_interpolated_body_3d as has_interpolated_body,
    has_owned_pose_history_3d as has_owned_pose_history,
    validate_collider_shape_3d as validate_shape, world_transform_3d as world_transform,
    BodyImpulses3D as BodyImpulses, BodyPose3D as BodyPose, BodyPoses3D as BodyPoses,
    Collider3D as Collider, ColliderShape3D as ColliderShape,
    InterpolatedPose3D as InterpolatedPose, PhysicsTeleport3D as PhysicsTeleport,
    SingularParentTransform3D as SingularParentTransform,
};
pub(crate) use rapier3d as rapier;
pub(crate) use rapier3d::pipeline::PhysicsWorld as RapierWorld;
pub(crate) use shapes::{nearest_face, same_shape, shape};

/// Physics takes only the entities of this dimension.
pub(crate) const DIMENSION: PhysicsDimension = PhysicsDimension::Three;

/// The name of the dimension, for the warnings.
pub(crate) const DIMENSION_NAME: &str = "3D";

pub(crate) const PLUGIN_NAME: &str = "phi_physics_3d";

/// The largest speed in units and radians per second at which Rapier corrects an overlap or a joint
/// past its limit. This is the default of Rapier.
pub(crate) const MAX_CORRECTION_SPEED: f32 = 3.0;

/// The slides of one floating move, as in Godot.
pub(crate) const FLOATING_SLIDES: usize = 6;

/// The name of the script call, for the errors.
pub(crate) const MOVE_AND_SLIDE: &str = "CharacterBody3D.moveAndSlide";

/// The examples of correct values, for the errors.
pub(crate) const POSITION_EXAMPLE: &str = "(0, 0, 0)";
pub(crate) const DIRECTION_EXAMPLE: &str = "(1, 0, 0)";
pub(crate) const VELOCITY_EXAMPLE: &str = "(0, 1, 0)";
pub(crate) const VALID_ROTATION: &str = "a unit rotation, such as (0, 0, 0, 1)";

/// The shared files must use this function. In 2D a rotation is one angle, so `rotation * vector`
/// also compiles there, but it multiplies the vector by the angle.
pub(crate) fn rotate(rotation: Rot, vector: Vect) -> Vect {
    rotation * vector
}

pub(crate) fn angle_with_no_sign(up: Vector, normal: Vector) -> f32 {
    up.angle_between(normal)
}

pub(crate) fn horizontal_tangent_dir(normal: Vector, up: Vector) -> Vector {
    normal.cross(up)
}

pub(crate) fn is_valid_rotation(rotation: Rot) -> bool {
    rotation.is_normalized()
}

pub(crate) fn zero_angular_velocity() -> Vector {
    Vector::ZERO
}

pub(crate) fn angular_velocity(body: &RigidBody) -> Vect {
    Vect::from_array(body.angvel().to_array())
}

pub(crate) fn gravity(settings: &PhysicsSettings) -> Vect {
    settings.gravity
}

pub(crate) fn add_line(lines: &mut DebugLines, start: Vector, end: Vector, color: Color) {
    lines.lines_3d.push(DebugLine3D {
        start: Vect::from_array(start.to_array()),
        end: Vect::from_array(end.to_array()),
        color,
    });
}
