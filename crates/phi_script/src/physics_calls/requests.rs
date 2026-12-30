//! The requests and the answers of the physics calls of one dimension.

use std::collections::HashMap;

use phi_core::{Entity, EntityHashMap};
use phi_scene::CharacterBody;
use serde::{Deserialize, Serialize};

use super::dim::{
    CharacterMove, CharacterMoveError, CharacterMovement, ColliderShape, PhysicsQueryError,
    PhysicsWorld, QueryOptions, RayHit, RayQuery, Rot, ShapeCastQuery, ShapeOverlapQuery, Vect,
    CAST_SHAPE, DIMENSION, INTERSECT_RAY, INTERSECT_SHAPE, MOVE_AND_SLIDE,
};
use crate::physics_calls::CallScene;
use crate::script_phase::ScriptPhase;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WireQueryOptions {
    mask: Option<Vec<String>>,
    #[serde(default)]
    exclude: Vec<i64>,
    #[serde(default)]
    include_sensors: bool,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Request {
    IntersectRay {
        from: Vect,
        direction: Vect,
        max_distance: f32,
        options: WireQueryOptions,
    },
    CastShape {
        shape: ColliderShape,
        from: Vect,
        direction: Vect,
        max_distance: f32,
        options: WireQueryOptions,
    },
    IntersectShape {
        shape: ColliderShape,
        position: Vect,
        options: WireQueryOptions,
    },
    MoveAndSlide {
        entity: i64,
        position: Vect,
        rotation: Rot,
        velocity: Vect,
        settings: CharacterBody,
    },
}

#[derive(Serialize)]
pub(crate) struct WireHit {
    entity: i64,
    point: Vect,
    normal: Vect,
    distance: f32,
}

#[derive(Serialize)]
pub(crate) struct WireSlideCollision {
    entity: i64,
    point: Vect,
    normal: Vect,
}

#[derive(Serialize)]
pub(crate) struct WireCharacterMovement {
    position: Vect,
    velocity: Vect,
    floor_normal: Option<Vect>,
    wall_normal: Option<Vect>,
    on_ceiling: bool,
    collisions: Vec<WireSlideCollision>,
}

#[derive(Serialize)]
#[serde(untagged)]
pub(crate) enum Response {
    Hit(Option<WireHit>),
    Overlaps(Vec<i64>),
    Character(WireCharacterMovement),
}

impl WireCharacterMovement {
    fn from_movement(
        movement: CharacterMovement,
        ids: &EntityHashMap<i64>,
    ) -> Result<Self, PhysicsCallError> {
        let collisions = movement
            .collisions
            .into_iter()
            .map(|hit| {
                Ok(WireSlideCollision {
                    entity: script_id(ids, hit.entity)?,
                    point: hit.point,
                    normal: hit.normal,
                })
            })
            .collect::<Result<_, PhysicsCallError>>()?;
        Ok(Self {
            position: movement.position,
            velocity: movement.velocity,
            floor_normal: movement.floor_normal,
            wall_normal: movement.wall_normal,
            on_ceiling: movement.on_ceiling,
            collisions,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum PhysicsCallError {
    #[error("The project has no {DIMENSION} physics world.")]
    NoWorld,
    #[error(transparent)]
    Query(#[from] PhysicsQueryError),
    #[error(transparent)]
    Character(#[from] CharacterMoveError),
    #[error("{MOVE_AND_SLIDE} works only in onFixedUpdate.")]
    WrongPhase,
    #[error("{MOVE_AND_SLIDE} needs a body in physics. Entity {0} joins at the next sync.")]
    UnknownCharacter(i64),
    #[error("The physics hit entity {0:?} is not in the script scene.")]
    UnknownEntity(Entity),
}

impl WireQueryOptions {
    fn resolve(self, ids: &HashMap<i64, Entity>) -> QueryOptions {
        QueryOptions {
            mask: self.mask,
            exclude: self
                .exclude
                .iter()
                .filter_map(|id| ids.get(id).copied())
                .collect(),
            include_sensors: self.include_sensors,
        }
    }
}

fn script_id(ids: &EntityHashMap<i64>, entity: Entity) -> Result<i64, PhysicsCallError> {
    ids.get(&entity)
        .copied()
        .ok_or(PhysicsCallError::UnknownEntity(entity))
}

fn wire_hit(hit: Option<RayHit>, ids: &EntityHashMap<i64>) -> Result<Response, PhysicsCallError> {
    hit.map(|hit| {
        Ok(WireHit {
            entity: script_id(ids, hit.entity)?,
            point: hit.point,
            normal: hit.normal,
            distance: hit.distance,
        })
    })
    .transpose()
    .map(Response::Hit)
}

impl Request {
    pub(crate) fn run(
        self,
        physics: Option<&mut PhysicsWorld>,
        scene: &CallScene,
    ) -> Result<Response, PhysicsCallError> {
        let physics = physics.ok_or(PhysicsCallError::NoWorld)?;
        match self {
            Self::IntersectRay {
                from,
                direction,
                max_distance,
                options,
            } => {
                let query = RayQuery {
                    from,
                    direction,
                    max_distance,
                    options: options.resolve(scene.js_to_world),
                };
                wire_hit(
                    physics.intersect_ray(INTERSECT_RAY, &query)?,
                    scene.world_to_js,
                )
            }
            Self::CastShape {
                shape,
                from,
                direction,
                max_distance,
                options,
            } => {
                let query = ShapeCastQuery {
                    shape,
                    ray: RayQuery {
                        from,
                        direction,
                        max_distance,
                        options: options.resolve(scene.js_to_world),
                    },
                };
                wire_hit(physics.cast_shape(CAST_SHAPE, &query)?, scene.world_to_js)
            }
            Self::IntersectShape {
                shape,
                position,
                options,
            } => {
                let query = ShapeOverlapQuery {
                    shape,
                    position,
                    options: options.resolve(scene.js_to_world),
                };
                let entities = physics.intersect_shape(INTERSECT_SHAPE, &query)?;
                entities
                    .into_iter()
                    .map(|entity| script_id(scene.world_to_js, entity))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Response::Overlaps)
            }
            Self::MoveAndSlide {
                entity,
                position,
                rotation,
                velocity,
                settings,
            } => {
                if scene.phase != ScriptPhase::FixedUpdate {
                    return Err(PhysicsCallError::WrongPhase);
                }
                let entity = scene
                    .js_to_world
                    .get(&entity)
                    .copied()
                    .ok_or(PhysicsCallError::UnknownCharacter(entity))?;
                let movement = physics.move_and_slide(&CharacterMove {
                    entity,
                    position,
                    rotation,
                    velocity,
                    settings,
                    fixed_dt: scene.fixed_dt,
                })?;
                WireCharacterMovement::from_movement(movement, scene.world_to_js)
                    .map(Response::Character)
            }
        }
    }
}
