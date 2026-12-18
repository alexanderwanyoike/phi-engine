//! Scripts spawn entities with particles, and the four script controls of the particles spike
//! card run with the real simulation.

mod script_particles_game;

use phi_core::Color;
use phi_scene::Particles;
use serde_json::Value;

use script_particles_game::*;

#[test]
fn script_spawns_one_shot_burst_that_despawns() {
    let mut app = start_scene(vec![entity("Spawner", &["HitSpawner"])]);
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    let hit = named(&app, "Hit");
    let spawned = app.world.get_component::<Particles>(hit).cloned();
    assert!(spawned.is_some(), "the spawned entity has particles");
    let spawned = spawned.unwrap();
    assert!(spawned.despawn_when_done);
    assert_eq!(spawned.tint, Color::rgba(1.0, 0.5, 0.25, 1.0));
    wait_for(&mut app, HIT_SPARK);
    app.step_frames(1, DT);
    assert_eq!(counts(&app, "Hit"), vec![24]);
    // The burst ends at 0.1 s and its shards live 0.25 s, so the entity goes after 0.35 s.
    app.step_frames(24, DT);
    assert!(
        !app.world.is_alive(hit),
        "the burst despawns its entity when it is done"
    );
    app.step_frames(1, DT);
    assert_eq!(script_error(&app), None);
    assert_eq!(reports(&app).last(), Some(&Value::from("the hit is gone")));
}
