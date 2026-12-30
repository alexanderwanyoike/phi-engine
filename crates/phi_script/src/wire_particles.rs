use phi_asset::AssetServer;
use phi_core::{Entity, EntityHashMap, World};
use phi_scene::{EmitterStatus, Particles, ParticlesState};
use serde::Serialize;

/// The particles of an entity at the start of a script phase.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct WireParticles {
    effect: Option<String>,
    playing: bool,
    finished: bool,
    tint: [f32; 4],
    /// In the order of the effect file.
    emitters: Vec<EmitterStatus>,
    /// The first patch of the entity that the effect refused at the last step.
    error: Option<String>,
}

impl WireParticles {
    pub(crate) fn read(world: &World, entity: Entity) -> Option<Self> {
        let particles = world.get_component::<Particles>(entity)?;
        let state = world.get_component::<ParticlesState>(entity);
        let server = world.get_resource::<AssetServer>();
        Some(Self {
            effect: server
                .and_then(|server| server.path(particles.effect))
                .map(ToString::to_string),
            playing: particles.playing,
            finished: state.is_some_and(|state| state.finished),
            tint: particles.tint.to_array(),
            emitters: emitters(server, particles, state),
            error: state.and_then(|state| state.error.clone()),
        })
    }
}

/// The emitter values of the entity apply at the next step, so `emitting` reads them. The
/// counts come from the last step.
fn emitters(
    server: Option<&AssetServer>,
    particles: &Particles,
    state: Option<&ParticlesState>,
) -> Vec<EmitterStatus> {
    let Some(effect) = server.and_then(|server| server.get(particles.effect)) else {
        return state
            .map(|state| state.emitters.clone())
            .unwrap_or_default();
    };
    effect
        .emitters()
        .iter()
        .map(|desc| EmitterStatus {
            name: desc.name.clone(),
            emitting: particles
                .emitters
                .get(&desc.name)
                .and_then(|patch| patch.emitting)
                .unwrap_or(desc.emitting),
            count: state
                .and_then(|state| {
                    state
                        .emitters
                        .iter()
                        .find(|status| status.name == desc.name)
                })
                .map_or(0, |status| status.count),
        })
        .collect()
}

/// The particles that the scripts have, by entity.
pub(crate) type AcceptedParticles = EntityHashMap<WireParticles>;

#[derive(Debug, Serialize)]
pub struct WireParticlesUpdate {
    id: i64,
    /// `None` when the entity no longer has `Particles`.
    particles: Option<WireParticles>,
}

pub(crate) struct ParticlesUpdates {
    pub updates: Vec<WireParticlesUpdate>,
    /// The particles that the scripts have when they accept the step.
    pub current: AcceptedParticles,
}

/// The particles that changed since the scripts last accepted a step. The data of a new entity
/// has its particles, so a new entity gets no update. A `retry` after a failed step has all
/// particles, because the scripts can have the particles of that step.
pub(crate) fn read_particles_updates(
    world: &World,
    ids: &EntityHashMap<i64>,
    accepted: &AcceptedParticles,
    last_accepted_id: i64,
    retry: bool,
) -> ParticlesUpdates {
    let mut updates = Vec::new();
    let mut current = AcceptedParticles::default();
    for (entity, _) in world.query::<Particles>() {
        let Some(&id) = ids.get(&entity) else {
            continue;
        };
        let Some(particles) = WireParticles::read(world, entity) else {
            continue;
        };
        if retry || (id <= last_accepted_id && accepted.get(&entity) != Some(&particles)) {
            updates.push(WireParticlesUpdate {
                id,
                particles: Some(particles.clone()),
            });
        }
        current.insert(entity, particles);
    }
    for entity in accepted
        .keys()
        .filter(|entity| !current.contains_key(entity))
    {
        if let Some(&id) = ids.get(entity) {
            updates.push(WireParticlesUpdate {
                id,
                particles: None,
            });
        }
    }
    // The query has the order of a hash map.
    updates.sort_by_key(|update| update.id);
    ParticlesUpdates { updates, current }
}
