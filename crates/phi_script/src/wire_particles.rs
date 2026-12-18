use phi_asset::AssetServer;
use phi_core::{Entity, World};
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
