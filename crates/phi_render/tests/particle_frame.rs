//! Tests that each frame takes the particle draws of the last step.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Entity, Vec3};
use phi_render::{with_current_frame, FrameDesc, ParticleFrame, RenderPlugin};
use phi_scene::{
    ParticleBlend, ParticleDraw, ParticleDraws, ParticleEffect, ParticleInstance, ParticleLook,
    ParticlePlace, Particles, ScenePlugin, Shape2D, ViewLayerNames,
};
use serde_json::json;

const PORTAL: &str = "portal";

fn draws(entity: Entity) -> ParticleDraws {
    ParticleDraws {
        draws: vec![ParticleDraw {
            entity,
            emitter: 0,
            place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
            blend: ParticleBlend::Add,
            look: ParticleLook::Shape(Shape2D::Circle),
            emissive: 2.0,
            instances: 0..1,
        }],
        instances: vec![ParticleInstance {
            position_size: [1.0, 2.0, 3.0, 0.5],
            ..ParticleInstance::default()
        }],
    }
}

/// An app with one entity on the portal layer and the draws of one step for it.
fn app() -> (App, ParticleDraws, u32) {
    let mut app = App::new();
    app.add_plugin(RenderPlugin);
    let names = ViewLayerNames::new(vec![PORTAL.to_owned()]).unwrap();
    let layer = names.layer(PORTAL).unwrap();
    app.world.insert_resource(names);
    let entity = app.world.spawn();
    app.world.insert_component(entity, layer);
    let draws = draws(entity);
    app.world.insert_resource(draws.clone());
    (app, draws, layer.bit())
}

#[test]
fn the_extract_step_moves_the_particle_draws_into_the_frame_with_their_layer_bits() {
    let (mut app, draws, portal) = app();
    app.step_frames(1, 1.0 / 60.0);
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    assert_eq!(frame.particles.draws, draws);
    assert_eq!(frame.particles.layer_bits, [portal]);
    assert!(app.world.get_resource::<ParticleDraws>().is_none());
}

#[test]
fn a_capture_between_two_steps_keeps_the_particles_of_the_last_step() {
    let (mut app, draws, portal) = app();
    app.step_frames(1, 1.0 / 60.0);
    let particles: ParticleFrame =
        with_current_frame(&mut app.world, |frame, _| frame.particles.clone());
    assert_eq!(particles.draws, draws);
    assert_eq!(particles.layer_bits, [portal]);
}

#[test]
fn soft_effects_is_true_when_an_entity_uses_a_loaded_effect_with_soft_edges() {
    for (soft_distance, expected) in [(0.0, false), (0.5, true)] {
        let path = "assets/effects/smoke.vfx";
        let reader = MemoryReader::default();
        let effect = json!({ "emitters": [
            { "name": "hard", "lifetime": 1 },
            { "name": "smoke", "lifetime": 1, "soft_distance": soft_distance },
        ] });
        reader
            .insert(path, effect.to_string().into_bytes())
            .unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(ScenePlugin)
            .add_plugin(RenderPlugin);
        let server = app.world.get_resource_mut::<AssetServer>().unwrap();
        let effect = server.load::<ParticleEffect>(path).unwrap();
        server
            .wait_ready(&[AssetPath::new(path).unwrap()], Duration::from_secs(2))
            .unwrap();
        let entity = app.world.spawn();
        app.world.insert_component(entity, Particles::new(effect));
        app.step_frames(1, 1.0 / 60.0);
        let frame = app.world.get_resource::<FrameDesc>().unwrap();
        assert_eq!(frame.particles.soft_effects, expected, "{soft_distance}");
    }
}
