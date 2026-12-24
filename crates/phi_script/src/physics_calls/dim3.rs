//! The physics calls of the 3D world.

mod dim {
    pub(super) use phi_physics::{
        CharacterMove3D as CharacterMove, CharacterMoveError,
        CharacterMovement3D as CharacterMovement, PhysicsQueryError,
        PhysicsWorld3D as PhysicsWorld, QueryOptions3D as QueryOptions, RayHit3D as RayHit,
        RayQuery3D as RayQuery, ShapeCastQuery3D as ShapeCastQuery,
        ShapeOverlapQuery3D as ShapeOverlapQuery,
    };
    pub(super) use phi_scene::ColliderShape3D as ColliderShape;

    pub(super) type Vect = phi_core::Vec3;
    pub(super) type Rot = phi_core::Quat;

    pub(super) const DIMENSION: &str = "3D";
    pub(super) const INTERSECT_RAY: &str = "Physics.intersectRay";
    pub(super) const CAST_SHAPE: &str = "Physics.castShape";
    pub(super) const INTERSECT_SHAPE: &str = "Physics.intersectShape";
    pub(super) const MOVE_AND_SLIDE: &str = "CharacterBody3D.moveAndSlide";
}

#[path = "requests.rs"]
mod requests;

pub(super) use requests::Request;
