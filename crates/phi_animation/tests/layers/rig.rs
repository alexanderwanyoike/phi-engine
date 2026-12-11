use phi_animation::{write_poses, AnimationPlugin};
use phi_asset::{AssetServer, MemoryReader};
use phi_core::{App, Entity, Name, Quat, Transform3D, Vec3, World};
use phi_scene::{
    animator_state, apply_scene_command, AnimatorState, GltfLoader, Model, PlayAnimationArgs,
    RenderPose3D, SceneCommand, SceneCommandResult, SceneError, ScenePlugin, SetAnimationLayerArgs,
    StopAnimationArgs,
};
use serde_json::json;

use crate::support::{
    animation::{add_animation, add_track, Track},
    glb, play_args, skin, spawn,
};

pub const RIG: &str = "assets/models/rig.glb";

/// A strip with a leg (`Tip`) and an upper body (`Spine` with its child `Arm`).
///
/// - `Walk` moves the leg, the spine and the arm.
/// - `Aim` moves only the arm.
/// - `Kick` moves only the leg.
/// - `Bend` turns the spine and the arm around Z, as a flat character does.
pub struct Rig {
    pub app: App,
    pub root: Entity,
}

impl Rig {
    pub fn new() -> Self {
        let reader = MemoryReader::default();
        reader.insert(RIG, rig_glb()).unwrap();
        let mut server = AssetServer::new(reader);
        server.add_loader(GltfLoader);
        server.load::<Model>(RIG).unwrap();
        server.poll();
        let mut app = App::new();
        app.add_plugin(ScenePlugin).add_plugin(AnimationPlugin);
        app.world.insert_resource(server);
        let root = spawn(&mut app.world, RIG);
        Self { app, root }
    }

    pub fn node(&self, name: &str) -> Entity {
        node(&self.app.world, name)
    }

    pub fn pose(&self, name: &str) -> Transform3D {
        *self
            .app
            .world
            .get_component::<Transform3D>(self.node(name))
            .unwrap()
    }

    /// The local position that the renderer shows between two fixed steps. With no render
    /// pose, the renderer shows the simulation pose.
    pub fn shown(&self, name: &str) -> Vec3 {
        let node = self.node(name);
        self.app
            .world
            .get_component::<RenderPose3D>(node)
            .map_or_else(|| self.pose(name), |pose| pose.0)
            .position
    }

    pub fn args(&self, clip: &str) -> PlayAnimationArgs {
        PlayAnimationArgs {
            speed: 0.0,
            time: Some(0.5),
            ..play_args(self.root, clip)
        }
    }

    pub fn on_layer(&self, clip: &str, layer: &str) -> PlayAnimationArgs {
        PlayAnimationArgs {
            layer: Some(layer.to_owned()),
            ..self.args(clip)
        }
    }

    pub fn layer(&self, layer: &str, bones: &[&str], weight: Option<f32>) -> SetAnimationLayerArgs {
        SetAnimationLayerArgs {
            id: self.root.to_u64(),
            layer: layer.to_owned(),
            bones: Some(bones.iter().map(|&bone| bone.to_owned()).collect()),
            weight,
        }
    }

    pub fn play(&mut self, args: PlayAnimationArgs) -> Result<AnimatorState, SceneError> {
        self.run(SceneCommand::PlayAnimation(args))
    }

    pub fn set_layer(&mut self, args: SetAnimationLayerArgs) -> Result<AnimatorState, SceneError> {
        self.run(SceneCommand::SetAnimationLayer(args))
    }

    pub fn stop(&mut self, args: StopAnimationArgs) -> Result<AnimatorState, SceneError> {
        self.run(SceneCommand::StopAnimation(args))
    }

    pub fn state(&self) -> AnimatorState {
        animator_state(&self.app.world, self.root.to_u64()).unwrap()
    }

    pub fn write(&mut self) {
        write_poses(&mut self.app.world).unwrap();
    }

    fn run(&mut self, command: SceneCommand) -> Result<AnimatorState, SceneError> {
        match apply_scene_command(&mut self.app.world, command)? {
            SceneCommandResult::Animation(state) => Ok(state),
            result => panic!("expected animation state, got {result:?}"),
        }
    }
}

pub fn node(world: &World, name: &str) -> Entity {
    world
        .query::<Name>()
        .into_iter()
        .find(|(_, found)| found.0 == name)
        .unwrap()
        .0
}

fn rig_glb() -> Vec<u8> {
    let (mut root, mut bin) = skin::skinned_mesh();
    let nodes = root["nodes"].as_array_mut().unwrap();
    nodes.push(json!({"name": "Spine", "translation": [0, 1, 0], "children": [5]}));
    nodes.push(json!({"name": "Arm", "translation": [1, 0, 0]}));
    root["nodes"][3]["children"]
        .as_array_mut()
        .unwrap()
        .push(json!(4));
    let walk = add_animation(&mut root, Some("Walk"));
    for (node, values) in [
        (1, [[0.0, 1.0, 0.0], [2.0, 1.0, 0.0]]),
        (4, [[0.0, 1.0, 0.0], [0.0, 3.0, 0.0]]),
        (5, [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0]]),
    ] {
        add_linear(&mut root, &mut bin, walk, node, "translation", &values);
    }
    let aim = add_animation(&mut root, Some("Aim"));
    add_linear(
        &mut root,
        &mut bin,
        aim,
        5,
        "translation",
        &[[1.0, 2.0, 0.0], [1.0, 2.0, 0.0]],
    );
    let kick = add_animation(&mut root, Some("Kick"));
    add_linear(
        &mut root,
        &mut bin,
        kick,
        1,
        "translation",
        &[[0.0, 2.0, 0.0], [0.0, 2.0, 0.0]],
    );
    let bend = add_animation(&mut root, Some("Bend"));
    let turn = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2).to_array();
    for node in [4, 5] {
        add_linear(&mut root, &mut bin, bend, node, "rotation", &[turn, turn]);
    }
    glb::glb(root, bin)
}

fn add_linear<const N: usize>(
    root: &mut serde_json::Value,
    bin: &mut Vec<u8>,
    clip: usize,
    node: usize,
    property: &str,
    values: &[[f32; N]],
) {
    add_track(
        root,
        bin,
        clip,
        Track {
            node,
            property,
            interpolation: "LINEAR",
            times: &[0.0, 1.0],
            values,
        },
    );
}
