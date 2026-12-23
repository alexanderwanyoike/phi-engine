use super::dim::{ColliderShape, Vect};
use super::ray_query::{QueryOptions, RayQuery};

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
