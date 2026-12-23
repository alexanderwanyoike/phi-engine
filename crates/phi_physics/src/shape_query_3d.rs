use crate::dim::{ColliderShape, Vect};
use crate::ray_query_3d::{QueryOptions, RayQuery};

#[derive(Debug)]
pub struct ShapeCastQuery {
    pub shape: ColliderShape,
    pub ray: RayQuery,
}

#[derive(Debug)]
pub struct ShapeOverlapQuery {
    pub shape: ColliderShape,
    pub position: Vect,
    pub options: QueryOptions,
}
