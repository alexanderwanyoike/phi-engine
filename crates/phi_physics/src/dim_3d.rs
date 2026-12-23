//! The parts of the physics that differ between 2D and 3D, for 3D.

pub(crate) mod compound_transforms;
pub(crate) mod parent_space;
pub(crate) mod rapier_math;
pub(crate) mod shapes;

pub(crate) use phi_core::{Quat as Rot, Transform3D as Transform, Vec3 as Vect};
pub(crate) use phi_scene::{
    has_interpolated_body_3d as has_interpolated_body,
    validate_collider_shape_3d as validate_shape, BodyImpulses3D as BodyImpulses,
    BodyPose3D as BodyPose, BodyPoses3D as BodyPoses, Collider3D as Collider,
    ColliderShape3D as ColliderShape, InterpolatedPose3D as InterpolatedPose,
    PhysicsTeleport3D as PhysicsTeleport, SingularParentTransform3D as SingularParentTransform,
};
pub(crate) use rapier3d as rapier;
