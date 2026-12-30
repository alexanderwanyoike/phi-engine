//! The parts of the physics that differ between 2D and 3D, for 2D.

use phi_core::Color;
use phi_scene::{DebugLine2D, DebugLines, PhysicsDimension};
use rapier2d::dynamics::RigidBody;
use rapier2d::math::Vector;

use crate::PhysicsSettings;

#[path = "dim_2d/cloth_lines.rs"]
mod cloth_lines;
#[path = "dim_2d/cloth_sync.rs"]
mod cloth_sync;
#[path = "dim_2d/compound_transforms.rs"]
mod compound_transforms;
#[path = "dim_2d/drive_data.rs"]
mod drive_data;
#[path = "dim_2d/joint_data.rs"]
mod joint_data;
#[path = "dim_2d/joint_in_world.rs"]
mod joint_in_world;
#[path = "dim_2d/parent_space.rs"]
mod parent_space;
#[path = "dim_2d/rapier_math.rs"]
pub(crate) mod rapier_math;
#[path = "dim_2d/shapes.rs"]
mod shapes;

pub(crate) use cloth_lines::add_cloth_lines;
pub(crate) use cloth_sync::ClothSync;
pub(crate) use compound_transforms::{body_stretch, own_transform, relative_transform};
pub(crate) use drive_data::{
    carried, drive_joint, drive_lift, drive_spin, own_mass_bits, weight_turn, world_pose,
};
pub(crate) use joint_data::{
    joined_pose, limit_unit, locked_frame, own_frame, rapier_joint, widened,
};
pub(crate) use joint_in_world::{centre, joint_in_world};
pub(crate) use parent_space::ParentSpace;
pub(crate) use phi_core::{Transform2D as Transform, Vec2 as Vect};
pub(crate) use phi_scene::{
    has_interpolated_body_2d as has_interpolated_body,
    validate_collider_shape_2d as validate_shape, world_transform_2d as world_transform,
    BodyImpulses2D as BodyImpulses, BodyPose2D as BodyPose, BodyPoses2D as BodyPoses,
    Collider2D as Collider, ColliderShape2D as ColliderShape,
    InterpolatedPose2D as InterpolatedPose, PhysicsTeleport2D as PhysicsTeleport,
    SingularParentTransform2D as SingularParentTransform,
};
pub(crate) use rapier2d as rapier;
pub(crate) use rapier2d::pipeline::PhysicsWorld as RapierWorld;
pub(crate) use shapes::{nearest_face, same_shape, shape};

/// A 2D rotation is an angle in radians.
pub(crate) type Rot = f32;

/// Physics takes only the entities of this dimension.
pub(crate) const DIMENSION: PhysicsDimension = PhysicsDimension::Two;

/// The name of the dimension, for the warnings.
pub(crate) const DIMENSION_NAME: &str = "2D";

pub(crate) const PLUGIN_NAME: &str = "phi_physics_2d";

/// The largest speed in units and radians per second at which Rapier corrects an overlap or a joint
/// past its limit. Rapier has no such cap for a gap in a joint. In 2D the limbs of a body often lie
/// below its heavy torso, because they cannot move to the side. With 3, the default of Rapier, the
/// small gaps in these joints then win, and a hinge stays up to 57 degrees past its limit.
pub(crate) const MAX_CORRECTION_SPEED: f32 = 10.0;

/// The slides of one floating move, as in Godot.
pub(crate) const FLOATING_SLIDES: usize = 4;

/// The name of the script call, for the errors.
pub(crate) const MOVE_AND_SLIDE: &str = "CharacterBody2D.moveAndSlide";

/// The examples of correct values, for the errors.
pub(crate) const POSITION_EXAMPLE: &str = "(0, 0)";
pub(crate) const DIRECTION_EXAMPLE: &str = "(1, 0)";
pub(crate) const VELOCITY_EXAMPLE: &str = "(0, 1)";
pub(crate) const VALID_ROTATION: &str = "a finite angle, such as 0";

pub(crate) fn rotate(rotation: Rot, vector: Vect) -> Vect {
    Vect::from_angle(rotation).rotate(vector)
}

/// `angle_to` gives a sign, and a surface that faces to the right gives a negative angle. Rapier
/// uses it with the sign, so a wall to the left of the character was a floor.
pub(crate) fn angle_with_no_sign(up: Vector, normal: Vector) -> f32 {
    up.angle_to(normal).abs()
}

/// A 2D surface has only one tangent, and the controller counts it as the vertical one.
pub(crate) fn horizontal_tangent_dir(_normal: Vector, _up: Vector) -> Vector {
    Vector::ZERO
}

pub(crate) fn is_valid_rotation(rotation: Rot) -> bool {
    rotation.is_finite()
}

pub(crate) fn zero_angular_velocity() -> f32 {
    0.0
}

pub(crate) fn angular_velocity(body: &RigidBody) -> f32 {
    body.angvel()
}

pub(crate) fn gravity(settings: &PhysicsSettings) -> Vect {
    settings.gravity_2d
}

pub(crate) fn add_line(lines: &mut DebugLines, start: Vector, end: Vector, color: Color) {
    lines.lines_2d.push(DebugLine2D {
        start: Vect::from_array(start.to_array()),
        end: Vect::from_array(end.to_array()),
        color,
    });
}

/// 2D has no clip poses, so no system other than the physics writes a pose history.
pub(crate) fn has_owned_pose_history(_: &phi_core::World, _: phi_core::Entity) -> bool {
    false
}
