use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use phi_core::{Entity, Vec3};
use phi_physics::{PhysicsQueryError, PhysicsWorld3D, QueryOptions3D, RayQuery3D};
use phi_scene::CollisionLayerNames;
use serde::{Deserialize, Serialize};

pub(crate) const PHYSICS_GLOBAL: &str = "__phiPhysics";

pub(crate) struct PhysicsCallContext {
    pub physics: Option<PhysicsWorld3D>,
    pub layers: CollisionLayerNames,
    pub js_to_world: HashMap<i64, Entity>,
    pub world_to_js: HashMap<Entity, i64>,
}

#[derive(Clone, Default)]
pub(crate) struct PhysicsCallSlot(Rc<RefCell<Option<PhysicsCallContext>>>);

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    IntersectRay {
        dimension: u8,
        from: Vec3,
        direction: Vec3,
        max_distance: f32,
        mask: Option<Vec<String>>,
        #[serde(default)]
        exclude: Vec<i64>,
        #[serde(default)]
        include_sensors: bool,
    },
}

#[derive(Serialize)]
struct WireRayHit {
    entity: i64,
    point: Vec3,
    normal: Vec3,
    distance: f32,
}

#[derive(Debug, thiserror::Error)]
enum PhysicsCallError {
    #[error("Physics can only run during a script phase.")]
    OutsidePhase,
    #[error("The project has no 3D physics world.")]
    NoWorld,
    #[error("Physics.intersectRay needs dimension 3. It got {0}.")]
    Dimension(u8),
    #[error("Invalid physics request: {0}")]
    Request(#[from] serde_json::Error),
    #[error(transparent)]
    Query(#[from] PhysicsQueryError),
    #[error("The physics hit entity {0:?} is not in the script scene.")]
    UnknownEntity(Entity),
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

    pub(crate) fn call(&self, input: &str) -> String {
        let response = self.dispatch(input).map_err(|error| error.to_string());
        serde_json::to_string(&response).expect("physics responses contain only JSON values")
    }

    fn dispatch(&self, input: &str) -> Result<Option<WireRayHit>, PhysicsCallError> {
        let mut slot = self.0.borrow_mut();
        let context = slot.as_mut().ok_or(PhysicsCallError::OutsidePhase)?;
        match serde_json::from_str(input)? {
            Request::IntersectRay {
                dimension,
                from,
                direction,
                max_distance,
                mask,
                exclude,
                include_sensors,
            } => {
                if dimension != 3 {
                    return Err(PhysicsCallError::Dimension(dimension));
                }
                let physics = context.physics.as_mut().ok_or(PhysicsCallError::NoWorld)?;
                let query = RayQuery3D {
                    from,
                    direction,
                    max_distance,
                    options: QueryOptions3D {
                        mask,
                        exclude: exclude
                            .iter()
                            .filter_map(|id| context.js_to_world.get(id).copied())
                            .collect(),
                        include_sensors,
                    },
                };
                physics
                    .intersect_ray(&query, &context.layers)?
                    .map(|hit| {
                        let entity = context
                            .world_to_js
                            .get(&hit.entity)
                            .copied()
                            .ok_or(PhysicsCallError::UnknownEntity(hit.entity))?;
                        Ok(WireRayHit {
                            entity,
                            point: hit.point,
                            normal: hit.normal,
                            distance: hit.distance,
                        })
                    })
                    .transpose()
            }
        }
    }
}
