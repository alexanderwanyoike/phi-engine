//! Umbrella facade crate for Phi Engine: declarative project loader (`phi.toml`),
//! window host, headless runner, and re-exports of the core kernel and official plugins.

mod project;
mod runner;
mod window;

pub use phi_audio as audio;
pub use phi_core as core;
pub use phi_input as input;
pub use phi_mcp as mcp;
pub use phi_net as net;
pub use phi_render as render;
pub use phi_rpc as rpc;
pub use phi_scene as scene;
pub use phi_script as script;

pub use project::{LoadedProject, ProjectError, ProjectManifest, ProjectMeta, WindowMeta};
pub use runner::{RunMode, init_logging, run_project};
pub use window::{WindowConfig, run_windowed};

pub mod prelude {
    pub use crate::project::{LoadedProject, ProjectManifest};
    pub use crate::runner::{RunMode, run_project};
    pub use crate::window::{WindowConfig, run_windowed};
    pub use phi_audio::{AudioPlugin, AudioStats, PlaySoundEvent, SoundEffect};
    pub use phi_core::{
        App, Color, Entity, Mat4, Name, Plugin, Quat, Stage, Tag, Time, Transform2D, Transform3D,
        Vec2, Vec3, World,
    };
    pub use phi_input::{
        AxisConfig, GamepadAxis, GamepadButton, InputBinding, InputMap, InputPlugin, InputSnapshot,
        InputState, KeyCode, MouseButton,
    };
    pub use phi_mcp::{McpProxy, McpServer};
    #[cfg(not(target_arch = "wasm32"))]
    pub use phi_net::{NetServerPlugin, UdpTransport};
    pub use phi_net::{NetClient, NetMessage, NetServer, ReplicatedEntity};
    pub use phi_render::{HeadlessRenderer, WindowedRenderer};
    pub use phi_rpc::{DEFAULT_RPC_ADDR, RpcClient, RpcDispatcher, RpcTcpServer};
    pub use phi_scene::{
        Camera2D, Camera3D, DirectionalLight, HudBar, HudOverlay, Material3D, Mesh3D, MeshShape3D,
        PointLight, PostProcessPatch, PostProcessSettings, SceneCommand, SceneDocument,
        ScenePlugin, ScriptAttachment, ScriptComponents, Shape2D, Sprite2D,
    };
    pub use phi_script::{ScriptPlugin, ScriptRuntime};
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::project::LoadedProject;
    use phi_audio::AudioStats;
    use phi_core::{Name, Transform2D, Transform3D};
    use phi_input::InputState;

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .unwrap()
            .parent()
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn neon_survivors_2d_project_loads_runs_oop_components_and_responds_to_input_map() {
        let project = LoadedProject::load(repo_root().join("examples/neon_survivors")).unwrap();
        let mut app = project.build_app(true).unwrap();
        app.startup();

        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_axis("move_x", 1.0);
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_action("shoot", true);

        app.step_frames(45, 1.0 / 60.0);

        let rt = app.world.get_resource::<phi_script::ScriptRuntime>().unwrap();
        assert!(rt.last_error.is_none(), "script runtime error: {:?}", rt.last_error);
        assert!(app.world.entity_count() > 10, "spawner and projectiles should populate scene");
        assert!(
            app.world.get_resource::<AudioStats>().unwrap().total_played > 0,
            "shooting and combat should trigger audio events"
        );
        let player_moved = app
            .world
            .query::<Transform2D>()
            .iter()
            .any(|(_, t)| t.position.x > 1.0);
        assert!(player_moved, "player should move via data-driven move_x axis");
    }

    #[test]
    fn crystal_runner_3d_project_loads_runs_3d_physics_and_jump_action() {
        let project = LoadedProject::load(repo_root().join("examples/crystal_runner_3d")).unwrap();
        let mut app = project.build_app(true).unwrap();
        app.startup();

        // Trigger jump + forward movement through the game's own phi.toml InputMap
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_action("jump", true);
        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_axis("move_z", -1.0);

        app.step_frames(15, 1.0 / 60.0);

        let rt = app.world.get_resource::<phi_script::ScriptRuntime>().unwrap();
        assert!(rt.last_error.is_none(), "script runtime error: {:?}", rt.last_error);
        assert!(app.world.entity_count() > 15, "3D arena manager should spawn pillars, shards, and sentinels");
        assert!(
            app.world.get_resource::<AudioStats>().unwrap().total_played > 0,
            "jumping should trigger jump audio event"
        );
        let jumped = app
            .world
            .query::<Transform3D>()
            .iter()
            .any(|(_, t)| t.position.y > 1.8 && t.position.z < 3.5);
        assert!(jumped, "hovercraft should jump and accelerate in 3D");
    }

    #[test]
    fn still_life_turns_the_sculpture_with_the_turn_axis() {
        let project = LoadedProject::load(repo_root().join("examples/still_life")).unwrap();
        let mut app = project.build_app(true).unwrap();
        app.startup();

        let sculpture = app
            .world
            .query::<Name>()
            .into_iter()
            .find_map(|(entity, name)| (name.0 == "Sculpture").then_some(entity))
            .expect("the scene has a Sculpture entity");
        let rotation = |app: &phi_core::App| {
            app.world
                .get_component::<Transform3D>(sculpture)
                .unwrap()
                .rotation
        };

        let at_rest = rotation(&app);
        app.step_frames(30, 1.0 / 60.0);
        assert!(rotation(&app).angle_between(at_rest) < 0.01);

        app.world
            .get_resource_mut::<InputState>()
            .unwrap()
            .set_synthetic_axis("turn", 1.0);
        app.step_frames(30, 1.0 / 60.0);

        let rt = app.world.get_resource::<phi_script::ScriptRuntime>().unwrap();
        assert!(rt.last_error.is_none(), "script runtime error: {:?}", rt.last_error);
        assert!(rotation(&app).angle_between(at_rest) > 0.1);
    }
}
