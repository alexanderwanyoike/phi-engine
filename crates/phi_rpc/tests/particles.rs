//! Tests the particle methods of the RPC.

use std::path::Path;

use phi_asset::{AssetServer, MemoryReader};
use phi_core::Color;
use phi_core::{App, Entity};
use phi_rpc::INVALID_PARAMS;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{ParticleAction, Particles, ScenePlugin};
use serde_json::{json, Value};

const SPARKS: &str = "assets/effects/sparks.vfx";

/// An app with the effect `SPARKS` in its asset store and one empty entity.
struct ParticleRpc {
    app: App,
    rpc: RpcDispatcher,
    entity: Entity,
}

impl ParticleRpc {
    fn new() -> Self {
        let reader = MemoryReader::default();
        let effect = json!({ "emitters": [
            { "name": "sparks", "lifetime": 1, "rate": 8 },
            { "name": "trail", "lifetime": 1, "rate": 4 }
        ] });
        reader
            .insert(SPARKS, effect.to_string().into_bytes())
            .unwrap();
        let mut app = App::new();
        app.insert_resource(AssetServer::new(reader))
            .add_plugin(ScenePlugin);
        let entity = app.world.spawn();
        let folder = ProjectFolder::new(Path::new(env!("CARGO_TARGET_TMPDIR")));
        Self {
            app,
            rpc: RpcDispatcher::new(64, 64, folder),
            entity,
        }
    }

    fn id(&self) -> u64 {
        self.entity.to_u64()
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.rpc.dispatch(&mut self.app, method, params)
    }

    /// The error message and the JSON-RPC code of a call that must fail.
    fn refuse(&mut self, method: &str, params: Value) -> (String, i32) {
        let error = self
            .rpc
            .dispatch_with_code(&mut self.app, method, params)
            .expect_err("the call must fail");
        (error.message, error.code)
    }

    fn actions(&mut self) -> Vec<ParticleAction> {
        self.app
            .world
            .get_component_mut::<Particles>(self.entity)
            .expect("the entity has Particles")
            .take_actions()
    }

    fn particles(&self) -> &Particles {
        self.app
            .world
            .get_component::<Particles>(self.entity)
            .expect("the entity has Particles")
    }

    /// Puts `SPARKS` on the entity.
    fn with_sparks() -> Self {
        let mut test = Self::new();
        let id = test.id();
        test.call("particles.set", json!({ "id": id, "effect": SPARKS }))
            .unwrap();
        test
    }
}

#[test]
fn particles_set_adds_the_component() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    let result = test.call(
        "particles.set",
        json!({ "id": id, "effect": SPARKS, "seed": 3, "despawn_when_done": true }),
    );
    assert_eq!(result, Ok(json!({ "kind": "updated", "id": id })));
    let export = test.call("scene.export", json!({})).unwrap();
    assert_eq!(
        export["entities"][0]["particles"],
        json!({ "effect": SPARKS, "seed": 3, "despawn_when_done": true })
    );
}

#[test]
fn particles_set_changes_only_the_given_values() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    test.call(
        "particles.set",
        json!({ "id": id, "playing": false, "tint": [1.0, 0.5, 0.25, 1.0] }),
    )
    .unwrap();
    test.call("particles.set", json!({ "id": id, "seed": 9 }))
        .unwrap();
    let particles = test.particles();
    assert!(!particles.playing);
    assert_eq!(particles.tint, Color::rgba(1.0, 0.5, 0.25, 1.0));
    assert_eq!(particles.seed, Some(9));
    assert!(!particles.despawn_when_done);
}

#[test]
fn particles_set_with_no_effect_needs_particles_on_the_entity() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    let (message, _) = test.refuse("particles.set", json!({ "id": id, "playing": true }));
    assert_eq!(
        message,
        format!("The entity {id} has no Particles. Give an effect with particles.set.")
    );
}

#[test]
fn particles_set_checks_the_tint_as_an_effect_file_colour() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let (message, code) = test.refuse(
        "particles.set",
        json!({ "id": id, "tint": [1e39, 1.0, 1.0, 1.0] }),
    );
    assert_eq!(
        message,
        "tint[0]: needs a number from -3.4e38 to 3.4e38. It got 1e39."
    );
    assert_eq!(code, INVALID_PARAMS);
}

#[test]
fn particles_set_gives_the_load_error_of_an_effect_file() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    let (message, _) = test.refuse(
        "particles.set",
        json!({ "id": id, "effect": "assets/effects/missing.vfx" }),
    );
    assert!(message.contains("assets/effects/missing.vfx"), "{message}");
    assert!(test
        .app
        .world
        .get_component::<Particles>(test.entity)
        .is_none());
}

#[test]
fn particles_clear_removes_the_live_particles_at_the_next_step() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let result = test.call("particles.clear", json!({ "id": id }));
    assert_eq!(result, Ok(json!({ "kind": "updated", "id": id })));
    assert_eq!(test.actions(), vec![ParticleAction::Clear]);
}

#[test]
fn particles_clear_needs_particles_on_the_entity() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    let (message, _) = test.refuse("particles.clear", json!({ "id": id }));
    assert_eq!(
        message,
        format!("The entity {id} has no Particles. Give an effect with particles.set.")
    );
}

#[test]
fn particles_burst_spawns_particles_at_the_next_step() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let result = test.call(
        "particles.burst",
        json!({ "id": id, "emitter": "trail", "count": 12 }),
    );
    assert_eq!(result, Ok(json!({ "kind": "updated", "id": id })));
    assert_eq!(
        test.actions(),
        vec![ParticleAction::Burst {
            emitter: "trail".to_owned(),
            count: 12
        }]
    );
}

#[test]
fn an_unknown_emitter_gives_the_nearest_name() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let (message, code) = test.refuse(
        "particles.burst",
        json!({ "id": id, "emitter": "trial", "count": 1 }),
    );
    assert_eq!(
        message,
        format!("Particles of {SPARKS} has no emitter 'trial'. Did you mean 'trail'?")
    );
    assert_eq!(code, INVALID_PARAMS);
    let (message, _) = test.refuse(
        "particles.burst",
        json!({ "id": id, "emitter": "smoke", "count": 1 }),
    );
    assert_eq!(
        message,
        format!("Particles of {SPARKS} has no emitter 'smoke'. It has sparks, trail.")
    );
    assert!(test.actions().is_empty());
}
