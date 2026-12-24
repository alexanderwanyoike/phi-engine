//! The physics queries of the 3D world.

mod dim {
    pub(super) use phi_physics::{
        PhysicsWorld3D as PhysicsWorld, QueryOptions3D as QueryOptions, RayHit3D as RayHit,
        RayQuery3D as RayQuery, ShapeCastQuery3D as ShapeCastQuery,
        ShapeOverlapQuery3D as ShapeOverlapQuery,
    };
    pub(super) use phi_scene::ColliderShape3D as ColliderShape;

    pub(super) type Vect = phi_core::Vec3;

    pub(super) const DIMENSION: &str = "3d";
    /// The count of the numbers in a vector.
    pub(super) const NUMBERS: usize = 3;
}

#[path = "queries.rs"]
mod queries;

pub(super) use queries::{overlap, ray_cast, shape_cast};
