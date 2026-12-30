//! Tests the particle methods of the RPC.

use std::path::Path;
use std::time::Duration;

use phi_asset::{AssetPath, AssetServer, MemoryReader, WaitError};
use phi_core::Color;
use phi_core::{App, Entity};
use phi_rpc::INVALID_PARAMS;
use phi_rpc::{ProjectFolder, RpcDispatcher};
use phi_scene::{
    patched_emitters, EmitterStatus, ParticleAction, Particles, ParticlesState, ScenePlugin,
};
use serde_json::{json, Value};

const SPARKS: &str = "assets/effects/sparks.vfx";
const SMOKE: &str = "assets/effects/smoke.vfx";
const BROKEN: &str = "assets/effects/broken.vfx";
/// An effect whose image is not in the project.
const INKED: &str = "assets/effects/inked.vfx";
const INK: &str = "assets/images/ink.png";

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
        reader
            .insert(BROKEN, br#"{ "emitters": [{ "name": "x" }] }"#.to_vec())
            .unwrap();
        let inked = json!({ "emitters": [{ "name": "ink", "lifetime": 1, "image": INK }] });
        reader
            .insert(INKED, inked.to_string().into_bytes())
            .unwrap();
        let smoke = json!({ "emitters": [{ "name": "puffs", "lifetime": 2 }] });
        reader
            .insert(SMOKE, smoke.to_string().into_bytes())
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

    /// Calls a method that must give the `updated` result.
    fn update(&mut self, method: &str, params: Value) {
        let id = self.id();
        let result = self.call(method, params);
        assert_eq!(result, Ok(json!({ "kind": "updated", "id": id })));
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

    /// The `particles` field of the entity in `scene.export`.
    fn exported(&mut self) -> Value {
        let export = self.call("scene.export", json!({})).unwrap();
        export["entities"][0]["particles"].clone()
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

#[test]
fn particles_set_emitter_adds_values_to_the_emitter() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let method = "particles.set_emitter";
    test.update(
        method,
        json!({ "id": id, "emitter": "sparks", "set": { "rate": 20 } }),
    );
    test.update(
        method,
        json!({ "id": id, "emitter": "sparks", "set": { "speed": [1, 2] } }),
    );
    assert_eq!(
        test.exported()["emitters"],
        json!({ "sparks": { "rate": 20.0, "speed": [1.0, 2.0] } })
    );
}

#[test]
fn particles_set_emitter_resets_before_it_sets() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let method = "particles.set_emitter";
    test.update(
        method,
        json!({ "id": id, "emitter": "sparks", "set": { "rate": 20 } }),
    );
    test.update(
        method,
        json!({ "id": id, "emitter": "sparks", "reset": true, "set": { "emitting": false } }),
    );
    assert_eq!(
        test.exported()["emitters"],
        json!({ "sparks": { "emitting": false } })
    );
    test.update(
        method,
        json!({ "id": id, "emitter": "sparks", "reset": true }),
    );
    assert_eq!(test.exported(), json!({ "effect": SPARKS }));
}

#[test]
fn particles_set_emitter_reports_bad_values_as_an_effect_file() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let method = "particles.set_emitter";
    for (set, expected) in [
        (
            json!({ "spred_degrees": 3 }),
            r#"set: unknown field "spred_degrees". Did you mean "spread_degrees"?"#,
        ),
        (
            json!({ "spread_degrees": 200 }),
            "set.spread_degrees: needs a value from 0 to 180. It got 200.",
        ),
        (
            json!({ "lifetime": "long" }),
            "set.lifetime: needs a number or [min, max], such as [1.5, 2.5].",
        ),
    ] {
        let (message, code) =
            test.refuse(method, json!({ "id": id, "emitter": "sparks", "set": set }));
        assert_eq!(message, expected);
        assert_eq!(code, INVALID_PARAMS);
    }
    let (message, _) = test.refuse(
        method,
        json!({ "id": id, "emitter": "sprks", "set": { "rate": 1 } }),
    );
    assert_eq!(
        message,
        format!("Particles of {SPARKS} has no emitter 'sprks'. Did you mean 'sparks'?")
    );
    assert_eq!(test.exported(), json!({ "effect": SPARKS }));
}

#[test]
fn a_new_effect_drops_the_emitter_values_of_the_old_one() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    test.update(
        "particles.set_emitter",
        json!({ "id": id, "emitter": "sparks", "set": { "rate": 20 } }),
    );
    test.call("particles.set", json!({ "id": id, "effect": SPARKS }))
        .unwrap();
    assert_eq!(test.exported()["emitters"]["sparks"]["rate"], 20.0);
    test.call("particles.set", json!({ "id": id, "effect": SMOKE }))
        .unwrap();
    assert_eq!(test.exported(), json!({ "effect": SMOKE }));
}

#[test]
fn particles_set_emitter_loads_a_new_image() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    test.update(
        "particles.set_emitter",
        json!({ "id": id, "emitter": "trail", "set": { "image": "assets/images/dot.png" } }),
    );
    let server = test.app.world.get_resource::<AssetServer>().unwrap();
    let effect = server.get(test.particles().effect).unwrap();
    let (emitters, error) = patched_emitters(&test.app.world, test.entity, &effect);
    assert_eq!(error, None);
    let image = emitters[1]
        .image_handle()
        .expect("the patch links the image");
    assert_eq!(
        server.path(image).map(ToString::to_string),
        Some("assets/images/dot.png".to_owned())
    );
}

#[test]
fn particles_state_gives_the_state_of_the_last_step() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let before = test.call("particles.state", json!({ "id": id }));
    assert_eq!(
        before,
        Ok(json!({
            "effect": SPARKS,
            "playing": true,
            "finished": false,
            "emitters": [],
            "error": null
        }))
    );
    test.app.world.insert_component(
        test.entity,
        ParticlesState {
            playing: false,
            finished: true,
            emitters: vec![EmitterStatus {
                name: "sparks".to_owned(),
                emitting: true,
                count: 0,
            }],
            error: Some("a bad patch".to_owned()),
        },
    );
    let after = test.call("particles.state", json!({ "id": id }));
    assert_eq!(
        after,
        Ok(json!({
            "effect": SPARKS,
            "playing": false,
            "finished": true,
            "emitters": [{ "name": "sparks", "emitting": true, "count": 0 }],
            "error": "a bad patch"
        }))
    );
}

#[test]
fn particles_state_needs_particles_on_the_entity() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    let (message, _) = test.refuse("particles.state", json!({ "id": id }));
    assert_eq!(
        message,
        format!("The entity {id} has no Particles. Give an effect with particles.set.")
    );
}

#[test]
fn particles_effects_lists_each_effect_with_its_state_and_users() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let refused = test.refuse("particles.set", json!({ "id": id, "effect": BROKEN }));
    assert!(
        refused.0.contains("missing field `lifetime`"),
        "{}",
        refused.0
    );
    test.app
        .world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .load::<phi_scene::ParticleEffect>(SMOKE)
        .unwrap();
    let listing = test.call("particles.effects", json!({}));
    assert_eq!(
        listing,
        Ok(json!({ "effects": [
            {
                "path": BROKEN,
                "state": "failed",
                "emitters": [],
                "users": [],
                "error": refused.0
            },
            {
                "path": SMOKE,
                "state": "loading",
                "emitters": [],
                "users": [],
                "error": null
            },
            {
                "path": SPARKS,
                "state": "ready",
                "emitters": ["sparks", "trail"],
                "users": [id],
                "error": null
            }
        ] }))
    );
}

#[test]
fn the_scene_listing_and_tree_show_the_particles() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    test.update(
        "particles.set",
        json!({ "id": id, "seed": 4, "tint": [1, 0.5, 0.5, 1] }),
    );
    let expected = json!({ "effect": SPARKS, "seed": 4, "tint": [1.0, 0.5, 0.5, 1.0] });
    let list = test.call("scene.list", json!({})).unwrap();
    assert_eq!(list["entities"][0]["particles"], expected);
    let tree = test.call("scene.tree", json!({})).unwrap();
    assert_eq!(tree["entities"][0]["particles"], expected);
}

#[test]
fn particles_set_on_a_despawned_entity_loads_no_effect() {
    let mut test = ParticleRpc::new();
    let id = test.id();
    test.app.world.despawn(test.entity);
    let (message, _) = test.refuse("particles.set", json!({ "id": id, "effect": SMOKE }));
    assert_eq!(
        message,
        format!("entity {id} does not exist or was despawned")
    );
    let server = test.app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server.state(&phi_asset::AssetPath::new(SMOKE).unwrap()),
        None
    );
}

#[test]
fn a_refused_emitter_patch_loads_no_image() {
    let mut test = ParticleRpc::with_sparks();
    let id = test.id();
    let image = "assets/images/dot.png";
    let (message, code) = test.refuse(
        "particles.set_emitter",
        json!({ "id": id, "emitter": "sparks", "set": { "image": image, "shape": "circle" } }),
    );
    assert_eq!(message, "set: give image or shape, not both.");
    assert_eq!(code, INVALID_PARAMS);
    let server = test.app.world.get_resource::<AssetServer>().unwrap();
    assert_eq!(
        server.state(&phi_asset::AssetPath::new(image).unwrap()),
        None
    );
}

#[test]
fn particles_effects_gives_the_error_of_a_missing_image_of_an_effect() {
    let mut test = ParticleRpc::new();
    let server = test.app.world.get_resource_mut::<AssetServer>().unwrap();
    server.load::<phi_scene::ParticleEffect>(INKED).unwrap();
    let path = |path: &str| [AssetPath::new(path).unwrap()];
    let timeout = Duration::from_secs(2);
    server.wait_ready(&path(INKED), timeout).unwrap();
    // The effect requests its image when it loads.
    let waited = server.wait_ready(&path(INK), timeout);
    assert!(matches!(waited, Err(WaitError::Failed(_))), "{waited:?}");

    let listing = test.call("particles.effects", json!({})).unwrap();
    assert_eq!(
        listing["effects"][0],
        json!({
            "path": INKED,
            "state": "failed",
            "emitters": ["ink"],
            "users": [],
            "error": format!("{INK}: the file is not in the project")
        })
    );
}
