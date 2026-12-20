#[path = "../../../phi_scene/tests/gltf_fixture/animation.rs"]
pub(super) mod animation;
#[path = "../../../phi_scene/tests/gltf_fixture/clip_only.rs"]
mod clip_only;
#[path = "../../../phi_scene/tests/gltf_fixture/glb.rs"]
pub(super) mod glb;
#[path = "../../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
pub(super) mod skin;

use animation::{add_animation, add_track, Track};
use phi_animation::AnimationPlugin;
use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Quat, Transform3D, Vec3, World};
use phi_scene::{
    animator_state, apply_scene_command, spawn_model, AnimatorState, GltfLoader, Model,
    ModelInstanceNode, ModelPath, PlayAnimationArgs, SceneCommand, SceneCommandResult, SceneError,
    ScenePlugin,
};
use serde_json::json;

pub const MODEL: &str = "assets/models/strip.glb";
pub const MOVES: &str = "assets/models/moves.glb";
pub const BAD: &str = "assets/models/bad.glb";
pub const UNREADY: &str = "assets/models/unready.glb";
pub const AMBIGUOUS: &str = "assets/models/ambiguous.glb";

pub struct Fixture {
    pub app: App,
    pub root: Entity,
    pub tip: Entity,
    pub reader: MemoryReader,
}

impl Fixture {
    pub fn new() -> Self {
        let reader = MemoryReader::default();
        reader.insert(MODEL, model_glb(1.0)).unwrap();
        reader.insert(MOVES, external_glb(false)).unwrap();
        reader.insert(BAD, external_glb(true)).unwrap();
        reader.insert(UNREADY, external_glb(false)).unwrap();
        let (mut root, bin) = skin::skinned_mesh();
        root["nodes"]
            .as_array_mut()
            .unwrap()
            .push(json!({"name": "Tip"}));
        root["nodes"][3]["children"]
            .as_array_mut()
            .unwrap()
            .push(json!(4));
        reader.insert(AMBIGUOUS, glb::glb(root, bin)).unwrap();
        let mut server = AssetServer::new(reader.clone());
        server.add_loader(GltfLoader);
        for path in [MODEL, MOVES, BAD, AMBIGUOUS] {
            server.load::<Model>(path).unwrap();
        }
        server.poll();

        let mut app = App::new();
        app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
        app.world.insert_resource(server);
        let root = spawn(&mut app.world, MODEL);
        let tip = app
            .world
            .query::<Name>()
            .into_iter()
            .find(|(_, name)| name.0 == "Tip")
            .unwrap()
            .0;
        Self {
            app,
            root,
            tip,
            reader,
        }
    }

    pub fn state(&self) -> AnimatorState {
        animator_state(&self.app.world, self.root.to_u64()).unwrap()
    }

    pub fn pose(&self) -> Transform3D {
        *self
            .app
            .world
            .get_component::<Transform3D>(self.tip)
            .unwrap()
    }

    pub fn play(&mut self, args: PlayAnimationArgs) -> Result<AnimatorState, SceneError> {
        match apply_scene_command(&mut self.app.world, SceneCommand::PlayAnimation(args))? {
            SceneCommandResult::Animation(state) => Ok(state),
            result => panic!("expected animation state, got {result:?}"),
        }
    }

    pub fn args(&self, name: &str) -> PlayAnimationArgs {
        play_args(self.root, name)
    }
}

pub fn play_args(root: Entity, name: &str) -> PlayAnimationArgs {
    PlayAnimationArgs {
        id: root.to_u64(),
        clip: name.to_owned(),
        from: None,
        crossfade: 0.0,
        speed: 1.0,
        looped: false,
        time: None,
        layer: None,
    }
}

pub fn spawn(world: &mut World, file: &str) -> Entity {
    let instance: ModelInstanceNode = serde_json::from_value(json!({"model": file})).unwrap();
    spawn_model(world, &instance, None).unwrap()
}

pub fn model_glb(length: f32) -> Vec<u8> {
    model_glb_named(length, "Move")
}

pub fn model_glb_named(length: f32, name: &str) -> Vec<u8> {
    let (mut root, mut bin) = skin::skinned_mesh();
    let move_clip = add_animation(&mut root, Some(name));
    add_track(
        &mut root,
        &mut bin,
        move_clip,
        Track {
            node: 1,
            property: "translation",
            interpolation: "LINEAR",
            times: &[0.0, length],
            values: &[[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]],
        },
    );
    let still = add_animation(&mut root, Some("Still"));
    add_track(
        &mut root,
        &mut bin,
        still,
        Track {
            node: 3,
            property: "scale",
            interpolation: "STEP",
            times: &[0.0, 1.0],
            values: &[[1.0; 3], [2.0; 3]],
        },
    );
    let turn = add_animation(&mut root, Some("Turn"));
    let rotation = -Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    add_track(
        &mut root,
        &mut bin,
        turn,
        Track {
            node: 1,
            property: "rotation",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[rotation.to_array(), rotation.to_array()],
        },
    );
    add_track(
        &mut root,
        &mut bin,
        turn,
        Track {
            node: 1,
            property: "scale",
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values: &[[3.0; 3], [3.0; 3]],
        },
    );
    glb::glb(root, bin)
}

pub fn external_glb(nonmatching: bool) -> Vec<u8> {
    let (mut root, mut bin) = clip_only::clip_only();
    if nonmatching {
        root["nodes"][1]["name"] = json!("Different armature");
    }
    root["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!({"name": "Missing"}));
    root["scenes"][0]["nodes"]
        .as_array_mut()
        .unwrap()
        .push(json!(3));
    let clip = add_animation(&mut root, Some("External"));
    for (node, values) in [
        (0, [[0.0, 1.0, 0.0], [0.0, 3.0, 0.0]]),
        (3, [[0.0; 3], [1.0; 3]]),
    ] {
        add_track(
            &mut root,
            &mut bin,
            clip,
            Track {
                node,
                property: "translation",
                interpolation: "LINEAR",
                times: &[0.0, 1.0],
                values: &values,
            },
        );
    }
    glb::glb(root, bin)
}

pub fn external_args(fixture: &Fixture, from: &str) -> PlayAnimationArgs {
    PlayAnimationArgs {
        from: Some(ModelPath::new(from).unwrap()),
        ..fixture.args("External")
    }
}

pub fn assert_position(actual: Vec3, expected: Vec3) {
    assert!(
        actual.abs_diff_eq(expected, 0.0001),
        "{actual:?} != {expected:?}"
    );
}

/// The log lines that `run` writes.
pub fn log_of(run: impl FnOnce()) -> String {
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};
    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(data)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = buffer.clone();
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(output.clone()))
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    let log = buffer.lock().unwrap().clone();
    String::from_utf8(log).unwrap()
}
