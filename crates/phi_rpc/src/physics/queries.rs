//! The physics queries of one dimension.

use phi_core::World;
use serde::Serialize;
use serde_json::{json, Value};

use super::dim::{
    ColliderShape, PhysicsWorld, QueryOptions, RayHit, RayQuery, ShapeCastQuery, ShapeOverlapQuery,
    Vect, DIMENSION, NUMBERS,
};
use crate::physics::found_entity::FoundEntity;
use crate::physics::query_args::{FilterArgs, OverlapArgs, RayCastArgs, ShapeCastArgs};
use crate::physics::{OVERLAP, RAY_CAST, SHAPE_CAST};
use crate::RpcErrorObject;

#[derive(Serialize)]
struct Hit {
    #[serde(flatten)]
    entity: FoundEntity,
    point: Vect,
    normal: Vect,
    distance: f32,
}

impl Hit {
    fn new(world: &World, hit: RayHit) -> Self {
        Self {
            entity: FoundEntity::new(world, hit.entity),
            point: hit.point,
            normal: hit.normal,
            distance: hit.distance,
        }
    }
}

pub(in crate::physics) fn ray_cast(
    world: &mut World,
    args: RayCastArgs,
) -> Result<Value, RpcErrorObject> {
    let query = ray_query(world, RAY_CAST, args)?;
    let hit = with_physics(world, RAY_CAST, |physics| {
        physics.intersect_ray(RAY_CAST, &query)
    })?;
    Ok(hit_answer(world, hit))
}

pub(in crate::physics) fn shape_cast(
    world: &mut World,
    args: ShapeCastArgs,
) -> Result<Value, RpcErrorObject> {
    let query = ShapeCastQuery {
        shape: shape(SHAPE_CAST, args.shape)?,
        ray: ray_query(world, SHAPE_CAST, args.ray)?,
    };
    let hit = with_physics(world, SHAPE_CAST, |physics| {
        physics.cast_shape(SHAPE_CAST, &query)
    })?;
    Ok(hit_answer(world, hit))
}

pub(in crate::physics) fn overlap(
    world: &mut World,
    args: OverlapArgs,
) -> Result<Value, RpcErrorObject> {
    let query = ShapeOverlapQuery {
        shape: shape(OVERLAP, args.shape)?,
        position: vector(OVERLAP, "position", &args.position)?,
        options: options(world, args.filter)?,
    };
    let entities = with_physics(world, OVERLAP, |physics| {
        physics.intersect_shape(OVERLAP, &query)
    })?;
    let entities: Vec<_> = entities
        .into_iter()
        .map(|entity| FoundEntity::new(world, entity))
        .collect();
    Ok(json!({ "entities": entities }))
}

fn hit_answer(world: &World, hit: Option<RayHit>) -> Value {
    json!({ "hit": hit.map(|hit| Hit::new(world, hit)) })
}

fn ray_query(
    world: &World,
    method: &'static str,
    args: RayCastArgs,
) -> Result<RayQuery, RpcErrorObject> {
    Ok(RayQuery {
        from: vector(method, "from", &args.from)?,
        direction: vector(method, "direction", &args.direction)?,
        max_distance: args.max_distance,
        options: options(world, args.filter)?,
    })
}

fn options(world: &World, filter: FilterArgs) -> Result<QueryOptions, RpcErrorObject> {
    Ok(QueryOptions {
        exclude: filter.excluded(world)?,
        mask: filter.mask,
        include_sensors: filter.include_sensors,
    })
}

fn shape(method: &str, shape: Value) -> Result<ColliderShape, RpcErrorObject> {
    serde_json::from_value(shape).map_err(|error| {
        RpcErrorObject::invalid_params(format!(
            "{method} with dimension {DIMENSION} got a wrong shape: {error}"
        ))
    })
}

fn vector(method: &str, field: &str, numbers: &[f32]) -> Result<Vect, RpcErrorObject> {
    let numbers = <[f32; NUMBERS]>::try_from(numbers).map_err(|_| {
        RpcErrorObject::invalid_params(format!(
            "{method} with dimension {DIMENSION} needs {field} with {NUMBERS} numbers. It got {}.",
            numbers.len()
        ))
    })?;
    Ok(Vect::from_array(numbers))
}

/// Runs `query` on the physics world after a sync with the scene, so that it sees each change of
/// the tools. The sync runs no step.
fn with_physics<T, E: std::fmt::Display>(
    world: &mut World,
    method: &str,
    query: impl FnOnce(&mut PhysicsWorld) -> Result<T, E>,
) -> Result<T, RpcErrorObject> {
    let mut physics = world.remove_resource::<PhysicsWorld>().ok_or_else(|| {
        RpcErrorObject::server_error(format!(
            "{method} needs {DIMENSION} physics, but this game has none."
        ))
    })?;
    physics.prepare_queries(world);
    let answer = query(&mut physics);
    world.insert_resource(physics);
    answer.map_err(RpcErrorObject::invalid_params)
}
