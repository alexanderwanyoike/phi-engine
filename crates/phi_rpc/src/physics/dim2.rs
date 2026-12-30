//! The physics queries of the 2D world.

mod dim {
    pub(super) use phi_physics::{
        PhysicsWorld2D as PhysicsWorld, QueryOptions2D as QueryOptions, RayHit2D as RayHit,
        RayQuery2D as RayQuery, ShapeCastQuery2D as ShapeCastQuery,
        ShapeOverlapQuery2D as ShapeOverlapQuery,
    };
    pub(super) use phi_scene::ColliderShape2D as ColliderShape;

    pub(super) type Vect = phi_core::Vec2;

    pub(super) const DIMENSION: &str = "2d";
    /// The count of the numbers in a vector.
    pub(super) const NUMBERS: usize = 2;
}

#[path = "queries.rs"]
mod queries;

pub(super) use queries::{overlap, ray_cast, shape_cast};
