//! Tests that `ParticleDraws` holds one draw for each emitter with live particles, with its
//! instances in world space and in spawn order.

mod common;

use common::{ParticleApp, STEP};
use phi_core::{Transform2D, Transform3D, Vec3};
use phi_scene::{
    ImageFilter, ParticleBlend, ParticleDraws, ParticleLook, ParticlePlace, Shape2D, TextureLink,
};
use serde_json::json;

fn draws(app: &ParticleApp) -> &ParticleDraws {
    app.app.world.get_resource::<ParticleDraws>().unwrap()
}

#[test]
fn each_emitter_with_particles_has_one_draw_of_world_instances_in_spawn_order() {
    let mut app = ParticleApp::with_emitters(
        &[
            json!({ "name": "sparks", "lifetime": 10, "rate": 64, "speed": 1, "direction": [1, 0, 0] }),
            json!({ "name": "idle", "lifetime": 10 }),
            json!({
                "name": "smoke", "lifetime": 10, "rate": 64, "space": "world",
                "blend": "add", "emissive": 3,
            }),
        ],
        Some(7),
    );
    let entity = app.entity;
    app.app
        .world
        .insert_component(entity, Transform3D::from_xyz(5.0, 0.0, 0.0));
    app.step(4, STEP);
    let draws = draws(&app);
    assert_eq!(draws.draws.len(), 2);
    let [sparks, smoke] = [&draws.draws[0], &draws.draws[1]];
    assert_eq!((sparks.entity, sparks.emitter), (entity, 0));
    assert_eq!((smoke.entity, smoke.emitter), (entity, 2));
    assert_eq!(
        sparks.place,
        ParticlePlace::ThreeD {
            centre: Vec3::new(5.0, 0.0, 0.0)
        }
    );
    assert_eq!((sparks.blend, sparks.emissive), (ParticleBlend::Alpha, 1.0));
    assert_eq!((smoke.blend, smoke.emissive), (ParticleBlend::Add, 3.0));
    assert_eq!(
        (sparks.instances.clone(), smoke.instances.clone()),
        (0..4, 4..8)
    );
    // The local sparks move along x from the entity. The oldest particle comes first.
    let x: Vec<f32> = draws.instances[0..4]
        .iter()
        .map(|instance| instance.position_size[0])
        .collect();
    assert_eq!(x, [5.0 + 3.0 * STEP, 5.0 + 2.0 * STEP, 5.0 + STEP, 5.0]);
    assert!(draws.instances[4..8]
        .iter()
        .all(|instance| instance.position_size[..3] == [5.0, 0.0, 0.0]));
}

#[test]
fn a_2d_draw_takes_the_z_of_its_entity() {
    let mut app = ParticleApp::new(json!({ "name": "sparks", "lifetime": 10, "rate": 64 }));
    let entity = app.entity;
    app.app
        .world
        .insert_component(entity, Transform2D::from_xy(1.0, 2.0).with_z(3.0));
    app.step(1, STEP);
    let draw = &draws(&app).draws[0];
    assert_eq!(draw.place, ParticlePlace::TwoD { z: 3.0 });
    assert_eq!(draws(&app).instances[0].position_size, [1.0, 2.0, 0.0, 0.1]);
    assert_eq!(app.emitter(0).store().len(), 1);
}

#[test]
fn a_draw_gives_the_shape_or_the_image_of_its_emitter() {
    let mut app = ParticleApp::with_emitters(
        &[
            json!({ "name": "dots", "lifetime": 10, "rate": 64 }),
            json!({ "name": "rings", "lifetime": 10, "rate": 64, "shape": "ring" }),
            json!({
                "name": "sparks", "lifetime": 10, "rate": 64,
                "image": "assets/images/spark.png", "filter": "pixelated",
            }),
        ],
        Some(7),
    );
    app.step(1, STEP);
    let image = app.emitter(2).desc().image_handle().unwrap();
    let looks: Vec<ParticleLook> = draws(&app).draws.iter().map(|draw| draw.look).collect();
    assert_eq!(
        looks,
        [
            ParticleLook::Shape(Shape2D::Circle),
            ParticleLook::Shape(Shape2D::Ring),
            ParticleLook::Image(TextureLink::Image(image), ImageFilter::Pixelated),
        ]
    );
}
