//! The physics calls of the 2D world.

mod dim {
    pub(super) use phi_physics::{
        CharacterMove2D as CharacterMove, CharacterMoveError2D as CharacterMoveError,
        CharacterMovement2D as CharacterMovement, PhysicsQueryError2D as PhysicsQueryError,
        PhysicsWorld2D as PhysicsWorld, QueryOptions2D as QueryOptions, RayHit2D as RayHit,
        RayQuery2D as RayQuery, ShapeCastQuery2D as ShapeCastQuery,
        ShapeOverlapQuery2D as ShapeOverlapQuery,
    };
    pub(super) use phi_scene::ColliderShape2D as ColliderShape;

    pub(super) type Vect = phi_core::Vec2;
    pub(super) type Rot = f32;

    pub(super) const DIMENSION: &str = "2D";
    pub(super) const INTERSECT_RAY: &str = "Physics2D.intersectRay";
    pub(super) const CAST_SHAPE: &str = "Physics2D.castShape";
    pub(super) const INTERSECT_SHAPE: &str = "Physics2D.intersectShape";
    pub(super) const MOVE_AND_SLIDE: &str = "CharacterBody2D.moveAndSlide";
}

#[path = "requests.rs"]
mod requests;

pub(super) use requests::Request;
