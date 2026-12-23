//! The parts of the physics that differ between 2D and 3D, for 3D.

use phi_core::{Color, Entity, World};
use phi_scene::{Collider2D, DebugLine3D, DebugLines};
use rapier3d::dynamics::RigidBody;
use rapier3d::math::Vector;

use crate::PhysicsSettings;

#[path = "dim_3d/compound_transforms.rs"]
mod compound_transforms;
#[path = "dim_3d/parent_space.rs"]
mod parent_space;
#[path = "dim_3d/rapier_math.rs"]
pub(crate) mod rapier_math;
#[path = "dim_3d/shapes.rs"]
mod shapes;

pub(crate) use compound_transforms::{body_stretch, own_transform, relative_transform};
pub(crate) use parent_space::ParentSpace;
pub(crate) use phi_core::{Quat as Rot, Transform3D as Transform, Vec3 as Vect};
pub(crate) use phi_scene::{
    has_interpolated_body_3d as has_interpolated_body,
    validate_collider_shape_3d as validate_shape, BodyImpulses3D as BodyImpulses,
    BodyPose3D as BodyPose, BodyPoses3D as BodyPoses, Collider3D as Collider,
    ColliderShape3D as ColliderShape, InterpolatedPose3D as InterpolatedPose,
    PhysicsTeleport3D as PhysicsTeleport, SingularParentTransform3D as SingularParentTransform,
};
pub(crate) use rapier3d as rapier;
pub(crate) use rapier3d::control::{
    CharacterAutostep, CharacterLength, KinematicCharacterController as CharacterController,
};
pub(crate) use rapier3d::pipeline::PhysicsWorld as RapierWorld;
pub(crate) use shapes::shape;

pub(crate) const PLUGIN_NAME: &str = "phi_physics_3d";

/// The names of the script calls, for the errors.
pub(crate) const INTERSECT_RAY: &str = "Physics.intersectRay";
pub(crate) const CAST_SHAPE: &str = "Physics.castShape";
pub(crate) const INTERSECT_SHAPE: &str = "Physics.intersectShape";
pub(crate) const MOVE_AND_SLIDE: &str = "CharacterBody3D.moveAndSlide";

/// The examples of correct values, for the errors.
pub(crate) const POSITION_EXAMPLE: &str = "(0, 0, 0)";
pub(crate) const DIRECTION_EXAMPLE: &str = "(1, 0, 0)";
pub(crate) const VELOCITY_EXAMPLE: &str = "(0, 1, 0)";
pub(crate) const VALID_ROTATION: &str = "a unit rotation, such as (0, 0, 0, 1)";

/// A 2D collider makes the entity a 2D body, also when it has a 3D transform.
pub(crate) fn is_of_other_dimension(world: &World, entity: Entity) -> bool {
    world.get_component::<Collider2D>(entity).is_some()
}

/// The shared files must use this function. In 2D a rotation is one angle, so `rotation * vector`
/// also compiles there, but it multiplies the vector by the angle.
pub(crate) fn rotate(rotation: Rot, vector: Vect) -> Vect {
    rotation * vector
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
