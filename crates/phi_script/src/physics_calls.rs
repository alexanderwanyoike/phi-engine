use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::script_phase::ScriptPhase;
use phi_core::{Entity, Quat, Vec3};
use phi_physics::{
    CharacterMove3D, CharacterMoveError, CharacterMovement3D, PhysicsQueryError, PhysicsWorld3D,
    QueryOptions3D, RayHit3D, RayQuery3D, ShapeCastQuery3D, ShapeOverlapQuery3D,
};
use phi_scene::CharacterBody;
use phi_scene::ColliderShape3D;
use serde::{Deserialize, Serialize};

pub(crate) const PHYSICS_GLOBAL: &str = "__phiPhysics";

pub(crate) struct PhysicsCallContext {
    pub physics: Option<PhysicsWorld3D>,
    pub phase: ScriptPhase,
    pub fixed_dt: f32,
    pub js_to_world: HashMap<i64, Entity>,
    pub world_to_js: HashMap<Entity, i64>,
}

#[derive(Clone, Default)]
pub(crate) struct PhysicsCallSlot(Rc<RefCell<Option<PhysicsCallContext>>>);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireQueryOptions {
    mask: Option<Vec<String>>,
    #[serde(default)]
    exclude: Vec<i64>,
    #[serde(default)]
    include_sensors: bool,
}

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    IntersectRay {
        dimension: u8,
        from: Vec3,
        direction: Vec3,
        max_distance: f32,
        options: WireQueryOptions,
    },
    CastShape {
        dimension: u8,
        shape: ColliderShape3D,
        from: Vec3,
        direction: Vec3,
        max_distance: f32,
        options: WireQueryOptions,
    },
    IntersectShape {
        dimension: u8,
        shape: ColliderShape3D,
        position: Vec3,
        options: WireQueryOptions,
    },
    MoveAndSlide {
        entity: i64,
        position: Vec3,
        rotation: Quat,
        velocity: Vec3,
        settings: CharacterBody,
    },
}

#[derive(Serialize)]
struct WireHit {
    entity: i64,
    point: Vec3,
    normal: Vec3,
    distance: f32,
}

#[derive(Serialize)]
struct WireSlideCollision {
    entity: i64,
    point: Vec3,
    normal: Vec3,
}

#[derive(Serialize)]
struct WireCharacterMovement {
    position: Vec3,
    velocity: Vec3,
    floor_normal: Option<Vec3>,
    wall_normal: Option<Vec3>,
    on_ceiling: bool,
    collisions: Vec<WireSlideCollision>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Response {
    Hit(Option<WireHit>),
    Overlaps(Vec<i64>),
    Character(WireCharacterMovement),
}

impl WireCharacterMovement {
    fn from_movement(
        movement: CharacterMovement3D,
        ids: &HashMap<Entity, i64>,
    ) -> Result<Self, PhysicsCallError> {
        let collisions = movement
            .collisions
            .into_iter()
            .map(|hit| {
                let entity = ids
                    .get(&hit.entity)
                    .copied()
                    .ok_or(PhysicsCallError::UnknownEntity(hit.entity))?;
                Ok(WireSlideCollision {
                    entity,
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
enum PhysicsCallError {
    #[error("Physics can only run during a script phase.")]
    OutsidePhase,
    #[error("The project has no 3D physics world.")]
    NoWorld,
    #[error("{call} needs dimension 3. It got {dimension}.")]
    Dimension { call: &'static str, dimension: u8 },
    #[error("Invalid physics request: {0}")]
    Request(#[from] serde_json::Error),
    #[error(transparent)]
    Query(#[from] PhysicsQueryError),
    #[error(transparent)]
    Character(#[from] CharacterMoveError),
    #[error("CharacterBody3D.moveAndSlide works only in onFixedUpdate.")]
    WrongPhase,
    #[error(
        "CharacterBody3D.moveAndSlide needs a body in physics. Entity {0} joins at the next sync."
    )]
    UnknownCharacter(i64),
    #[error("The physics hit entity {0:?} is not in the script scene.")]
    UnknownEntity(Entity),
}

impl WireQueryOptions {
    fn resolve(self, ids: &HashMap<i64, Entity>) -> QueryOptions3D {
        QueryOptions3D {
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

fn require_3d(call: &'static str, dimension: u8) -> Result<(), PhysicsCallError> {
    if dimension == 3 {
        Ok(())
    } else {
        Err(PhysicsCallError::Dimension { call, dimension })
    }
}

fn script_id(ids: &HashMap<Entity, i64>, entity: Entity) -> Result<i64, PhysicsCallError> {
    ids.get(&entity)
        .copied()
        .ok_or(PhysicsCallError::UnknownEntity(entity))
}

fn wire_hit(
    hit: Option<RayHit3D>,
    ids: &HashMap<Entity, i64>,
) -> Result<Response, PhysicsCallError> {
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

impl PhysicsCallSlot {
    pub(crate) fn with_context<T>(
        &self,
        context: PhysicsCallContext,
        run: impl FnOnce() -> T,
    ) -> (T, PhysicsCallContext) {
        let old = self.0.replace(Some(context));
        assert!(old.is_none(), "a script phase cannot be nested");
        let result = run();
        let context = self.0.take().expect("the script phase owns its context");
        (result, context)
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn intersect_ray_native(
        &self,
        from: Vec3,
        direction: Vec3,
        max_distance: f32,
        include_sensors: bool,
    ) -> Result<Option<[f64; 8]>, String> {
        let mut slot = self.0.borrow_mut();
        let context = slot
            .as_mut()
            .ok_or_else(|| PhysicsCallError::OutsidePhase.to_string())?;
        let physics = context
            .physics
            .as_mut()
            .ok_or_else(|| PhysicsCallError::NoWorld.to_string())?;
        let hit = physics
            .intersect_ray(&RayQuery3D {
                from,
                direction,
                max_distance,
                options: QueryOptions3D {
                    mask: None,
                    exclude: Vec::new(),
                    include_sensors,
                },
            })
            .map_err(|e| e.to_string())?;
        match hit {
            None => Ok(None),
            Some(hit) => {
                let entity = context
                    .world_to_js
                    .get(&hit.entity)
                    .copied()
                    .ok_or_else(|| PhysicsCallError::UnknownEntity(hit.entity).to_string())?;
                Ok(Some([
                    entity as f64,
                    hit.point.x as f64,
                    hit.point.y as f64,
                    hit.point.z as f64,
                    hit.normal.x as f64,
                    hit.normal.y as f64,
                    hit.normal.z as f64,
                    hit.distance as f64,
                ]))
            }
        }
    }

    pub(crate) fn call(&self, input: &str) -> String {
        let response = self.dispatch(input).map_err(|error| error.to_string());
        serde_json::to_string(&response).expect("physics responses contain only JSON values")
    }

    fn dispatch(&self, input: &str) -> Result<Response, PhysicsCallError> {
        let mut slot = self.0.borrow_mut();
        let context = slot.as_mut().ok_or(PhysicsCallError::OutsidePhase)?;
        let physics = context.physics.as_mut().ok_or(PhysicsCallError::NoWorld)?;
        match serde_json::from_str(input)? {
            Request::IntersectRay {
                dimension,
                from,
                direction,
                max_distance,
                options,
            } => {
                require_3d("Physics.intersectRay", dimension)?;
                let query = RayQuery3D {
                    from,
                    direction,
                    max_distance,
                    options: options.resolve(&context.js_to_world),
                };
                wire_hit(physics.intersect_ray(&query)?, &context.world_to_js)
            }
            Request::CastShape {
                dimension,
                shape,
                from,
                direction,
                max_distance,
                options,
            } => {
                require_3d("Physics.castShape", dimension)?;
                let query = ShapeCastQuery3D {
                    shape,
                    ray: RayQuery3D {
                        from,
                        direction,
                        max_distance,
                        options: options.resolve(&context.js_to_world),
                    },
                };
                wire_hit(physics.cast_shape(&query)?, &context.world_to_js)
            }
            Request::IntersectShape {
                dimension,
                shape,
                position,
                options,
            } => {
                require_3d("Physics.intersectShape", dimension)?;
                let query = ShapeOverlapQuery3D {
                    shape,
                    position,
                    options: options.resolve(&context.js_to_world),
                };
                let entities = physics.intersect_shape(&query)?;
                entities
                    .into_iter()
                    .map(|entity| script_id(&context.world_to_js, entity))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Response::Overlaps)
            }
            Request::MoveAndSlide {
                entity,
                position,
                rotation,
                velocity,
                settings,
            } => {
                if context.phase != ScriptPhase::FixedUpdate {
                    return Err(PhysicsCallError::WrongPhase);
                }
                let entity = context
                    .js_to_world
                    .get(&entity)
                    .copied()
                    .ok_or(PhysicsCallError::UnknownCharacter(entity))?;
                let movement = physics.move_and_slide(&CharacterMove3D {
                    entity,
                    position,
                    rotation,
                    velocity,
                    settings,
                    fixed_dt: context.fixed_dt,
                })?;
                Ok(Response::Character(WireCharacterMovement::from_movement(
                    movement,
                    &context.world_to_js,
                )?))
            }
        }
    }
}
