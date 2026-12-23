use crate::dim::{ColliderShape, Vect};
use crate::{QueryOptions3D, RayQuery3D};

#[derive(Debug)]
pub struct ShapeCastQuery3D {
    pub shape: ColliderShape,
    pub ray: RayQuery3D,
}

#[derive(Debug)]
pub struct ShapeOverlapQuery3D {
    pub shape: ColliderShape,
    pub position: Vect,
    pub options: QueryOptions3D,
}
