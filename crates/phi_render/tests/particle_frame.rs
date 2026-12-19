//! Tests that each frame takes the particle draws of the last step.

use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader};
use phi_core::{App, Entity, Vec3};
use phi_render::{with_current_frame, FrameDesc, ParticleFrame, RenderPlugin};
use phi_scene::{
    Camera3D, ParticleBlend, ParticleDraw, ParticleDraws, ParticleEffect, ParticleInstance,
    ParticleLook, ParticlePlace, ParticleQuadKind, Particles, ScenePlugin, Shape2D, ViewLayerNames,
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
            quad: ParticleQuadKind::Billboard,
            flipbook: None,
            emissive: 2.0,
            soft_distance: 0.0,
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
fn soft_effects_tells_of_a_loaded_effect_with_soft_edges() {
    for (soft_distance, soft) in [(0.0, false), (0.5, true)] {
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
        let expected: Vec<_> = soft
            .then(|| AssetPath::new(path).unwrap())
            .into_iter()
            .collect();
        assert_eq!(frame.particles.soft_effects, soft, "{soft_distance}");
        assert_eq!(
            frame.particles.soft_effect_paths, expected,
            "{soft_distance}"
        );
    }
}

/// The camera looks along -x, so the view depth of a particle is its x and not its z. The z
/// values make the order by distance to the camera differ from the order by view depth.
#[test]
fn the_extract_sorts_alpha_3d_draws_far_to_near_and_keeps_the_order_of_other_draws() {
    let xs = [0.0, -4.0, 2.0, -1.0];
    let zs = [6.0, -3.0, 0.0, 1.0];
    let mut app = App::new();
    app.add_plugin(RenderPlugin);
    app.world.insert_resource(Camera3D {
        position: Vec3::new(5.0, 0.0, 0.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    let entity = app.world.spawn();
    let draw = |blend, place, start: u32| ParticleDraw {
        entity,
        emitter: 0,
        place,
        blend,
        look: ParticleLook::Shape(Shape2D::Circle),
        quad: ParticleQuadKind::Billboard,
        flipbook: None,
        emissive: 1.0,
        soft_distance: 0.0,
        instances: start..start + 4,
    };
    let in_3d = ParticlePlace::ThreeD { centre: Vec3::ZERO };
    let draws = vec![
        draw(ParticleBlend::Alpha, in_3d, 0),
        draw(ParticleBlend::Add, in_3d, 4),
        draw(ParticleBlend::Alpha, ParticlePlace::TwoD { z: 0.0 }, 8),
    ];
    let instances = (0..3)
        .flat_map(|_| xs.iter().zip(zs))
        .map(|(&x, z)| ParticleInstance {
            position_size: [x, 0.0, z, 0.5],
            ..ParticleInstance::default()
        })
        .collect();
    app.world
        .insert_resource(ParticleDraws { draws, instances });
    app.step_frames(1, 1.0 / 60.0);
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let xs_of = |range: std::ops::Range<usize>| -> Vec<f32> {
        frame.particles.draws.instances[range]
            .iter()
            .map(|instance| instance.position_size[0])
            .collect()
    };
    assert_eq!(xs_of(0..4), [-4.0, -1.0, 0.0, 2.0]);
    assert_eq!(xs_of(4..8), xs);
    assert_eq!(xs_of(8..12), xs);
}

/// Particles at the same view depth keep their spawn order. The camera looks along -x, so the
/// y values only name the particles. Small slices sort by insertion, which keeps equal items in
/// order also in an unstable sort, so this test needs more than 20 particles.
#[test]
fn the_extract_sort_keeps_the_spawn_order_of_particles_at_one_depth() {
    let mut app = App::new();
    app.add_plugin(RenderPlugin);
    app.world.insert_resource(Camera3D {
        position: Vec3::new(5.0, 0.0, 0.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    let entity = app.world.spawn();
    let x_of = |i: u16| if i.is_multiple_of(2) { 0.0 } else { -4.0 };
    let instances: Vec<ParticleInstance> = (0..64u16)
        .map(|i| ParticleInstance {
            position_size: [x_of(i), f32::from(i), 0.0, 0.5],
            ..ParticleInstance::default()
        })
        .collect();
    let draws = vec![ParticleDraw {
        entity,
        emitter: 0,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend: ParticleBlend::Alpha,
        look: ParticleLook::Shape(Shape2D::Circle),
        quad: ParticleQuadKind::Billboard,
        flipbook: None,
        emissive: 1.0,
        soft_distance: 0.0,
        instances: 0..64,
    }];
    app.world
        .insert_resource(ParticleDraws { draws, instances });
    app.step_frames(1, 1.0 / 60.0);
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let ys: Vec<f32> = frame
        .particles
        .draws
        .instances
        .iter()
        .map(|instance| instance.position_size[1])
        .collect();
    let far_then_near: Vec<f32> = (0..64u16)
        .filter(|i| !i.is_multiple_of(2))
        .chain((0..64u16).filter(|i| i.is_multiple_of(2)))
        .map(f32::from)
        .collect();
    assert_eq!(ys, far_then_near);
}

/// A ribbon joins its points in spawn order, so the extract does not sort an alpha 3D ribbon.
#[test]
fn the_extract_keeps_the_point_order_of_an_alpha_3d_ribbon() {
    let xs = [0.0, -4.0, 2.0, -1.0];
    let mut app = App::new();
    app.add_plugin(RenderPlugin);
    app.world.insert_resource(Camera3D {
        position: Vec3::new(5.0, 0.0, 0.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    let entity = app.world.spawn();
    let draws = vec![ParticleDraw {
        entity,
        emitter: 0,
        place: ParticlePlace::ThreeD { centre: Vec3::ZERO },
        blend: ParticleBlend::Alpha,
        look: ParticleLook::Shape(Shape2D::Circle),
        quad: ParticleQuadKind::Ribbon,
        flipbook: None,
        emissive: 1.0,
        soft_distance: 0.0,
        instances: 0..4,
    }];
    let instances = xs
        .iter()
        .map(|&x| ParticleInstance {
            position_size: [x, 0.0, 0.0, 0.5],
            ..ParticleInstance::default()
        })
        .collect();
    app.world
        .insert_resource(ParticleDraws { draws, instances });
    app.step_frames(1, 1.0 / 60.0);
    let frame = app.world.get_resource::<FrameDesc>().unwrap();
    let order: Vec<f32> = frame
        .particles
        .draws
        .instances
        .iter()
        .map(|instance| instance.position_size[0])
        .collect();
    assert_eq!(order, xs);
}
