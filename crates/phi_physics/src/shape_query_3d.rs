use phi_core::Vec3;
use phi_scene::ColliderShape3D;

use crate::{QueryOptions3D, RayQuery3D};

#[derive(Debug)]
pub struct ShapeCastQuery3D {
    pub shape: ColliderShape3D,
    pub ray: RayQuery3D,
}

#[derive(Debug)]
pub struct ShapeOverlapQuery3D {
    pub shape: ColliderShape3D,
    pub position: Vec3,
    pub options: QueryOptions3D,
}
