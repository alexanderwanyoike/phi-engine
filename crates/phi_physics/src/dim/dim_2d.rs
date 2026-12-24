//! The parts of the physics that differ between 2D and 3D, for 2D.

use phi_core::Color;
use phi_scene::{DebugLine2D, DebugLines, PhysicsDimension};
use rapier2d::dynamics::RigidBody;
use rapier2d::math::Vector;

use crate::PhysicsSettings;

// The controller of rapier2d gives the angle of a surface with a sign, so Phi uses a copy with the
// correction. ADR 0013 gives the reason.
#[path = "dim_2d/character_controller.rs"]
mod character_controller;
#[path = "dim_2d/compound_transforms.rs"]
mod compound_transforms;
#[path = "dim_2d/parent_space.rs"]
mod parent_space;
#[path = "dim_2d/rapier_math.rs"]
pub(crate) mod rapier_math;
#[path = "dim_2d/shapes.rs"]
mod shapes;

pub(crate) use character_controller::{
    CharacterAutostep, CharacterLength, KinematicCharacterController as CharacterController,
};
pub(crate) use compound_transforms::{body_stretch, own_transform, relative_transform};
pub(crate) use parent_space::ParentSpace;
pub(crate) use phi_core::{Transform2D as Transform, Vec2 as Vect};
pub(crate) use phi_scene::{
    has_interpolated_body_2d as has_interpolated_body,
    validate_collider_shape_2d as validate_shape, BodyImpulses2D as BodyImpulses,
    BodyPose2D as BodyPose, BodyPoses2D as BodyPoses, Collider2D as Collider,
    ColliderShape2D as ColliderShape, InterpolatedPose2D as InterpolatedPose,
    PhysicsTeleport2D as PhysicsTeleport, SingularParentTransform2D as SingularParentTransform,
};
pub(crate) use rapier2d as rapier;
pub(crate) use rapier2d::pipeline::PhysicsWorld as RapierWorld;
pub(crate) use shapes::{same_shape, shape};

/// A 2D rotation is an angle in radians.
pub(crate) type Rot = f32;

/// Physics takes only the entities of this dimension.
pub(crate) const DIMENSION: PhysicsDimension = PhysicsDimension::Two;

pub(crate) const PLUGIN_NAME: &str = "phi_physics_2d";

/// The names of the script calls, for the errors.
pub(crate) const INTERSECT_RAY: &str = "Physics2D.intersectRay";
pub(crate) const CAST_SHAPE: &str = "Physics2D.castShape";
pub(crate) const INTERSECT_SHAPE: &str = "Physics2D.intersectShape";
pub(crate) const MOVE_AND_SLIDE: &str = "CharacterBody2D.moveAndSlide";

/// The examples of correct values, for the errors.
pub(crate) const POSITION_EXAMPLE: &str = "(0, 0)";
pub(crate) const DIRECTION_EXAMPLE: &str = "(1, 0)";
pub(crate) const VELOCITY_EXAMPLE: &str = "(0, 1)";
pub(crate) const VALID_ROTATION: &str = "a finite angle, such as 0";

pub(crate) fn rotate(rotation: Rot, vector: Vect) -> Vect {
    Vect::from_angle(rotation).rotate(vector)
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
