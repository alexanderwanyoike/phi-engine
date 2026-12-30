//! Fixed-step physics for scene bodies and colliders.

// `dim2` and `dim3` load the same shared files on purpose. Each gives them its own module `dim`.
#![allow(clippy::duplicate_mod)]

mod cloth_edge;
mod collider_kind;
mod dim2;
mod dim3;
#[cfg(test)]
mod joint_mirror_tests;
mod physics_counts;
mod physics_settings;

pub use dim2::{
    CharacterMove as CharacterMove2D, CharacterMoveError as CharacterMoveError2D,
    CharacterMovement as CharacterMovement2D, PhysicsPlugin as Physics2DPlugin,
    PhysicsQueryError as PhysicsQueryError2D, PhysicsWorld as PhysicsWorld2D,
    QueryOptions as QueryOptions2D, RayHit as RayHit2D, RayQuery as RayQuery2D,
    ShapeCastQuery as ShapeCastQuery2D, ShapeOverlapQuery as ShapeOverlapQuery2D,
    SlideCollision as SlideCollision2D,
};
pub use dim3::{
    colliders_overlap as colliders_overlap_3d, CharacterMove as CharacterMove3D,
    CharacterMoveError, CharacterMovement as CharacterMovement3D, PhysicsPlugin as Physics3DPlugin,
    PhysicsQueryError, PhysicsWorld as PhysicsWorld3D, QueryOptions as QueryOptions3D,
    RayHit as RayHit3D, RayQuery as RayQuery3D, ShapeCastQuery as ShapeCastQuery3D,
    ShapeOverlapQuery as ShapeOverlapQuery3D, SlideCollision as SlideCollision3D,
};
pub use physics_counts::PhysicsCounts;
pub use physics_settings::PhysicsSettings;
