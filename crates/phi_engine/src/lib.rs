//! Umbrella facade crate for Phi Engine, re-exporting the non-plugin core kernel,
//! official plugins, native RPC/MCP adapters, netcode, and zero-boilerplate game runner.

mod runner;

pub use phi_audio as audio;
pub use phi_core as core;
pub use phi_input as input;
pub use phi_mcp as mcp;
pub use phi_net as net;
pub use phi_render as render;
pub use phi_rpc as rpc;
pub use phi_scene as scene;
pub use phi_script as script;
pub use runner::{GameConfig, init_logging, run_game};

pub mod prelude {
    pub use crate::runner::{GameConfig, run_game};
    pub use phi_audio::{AudioPlugin, AudioStats, PlaySoundEvent, SoundEffect};
    pub use phi_core::{
        App, Color, Entity, Mat4, Name, Plugin, Quat, Stage, Tag, Time, Transform2D, Transform3D,
        Vec2, Vec3, World,
    };
    pub use phi_input::{ActionState, InputPlugin, InputState, KeyCode, SyntheticInput};
    pub use phi_mcp::{McpProxy, McpServer};
    #[cfg(not(target_arch = "wasm32"))]
    pub use phi_net::{NetServerPlugin, UdpTransport};
    pub use phi_net::{NetClient, NetMessage, NetServer, ReplicatedEntity};
    pub use phi_render::{HeadlessRenderer, WindowedRenderer};
    pub use phi_rpc::{DEFAULT_RPC_ADDR, RpcClient, RpcDispatcher, RpcTcpServer};
    pub use phi_scene::{
        Camera2D, Camera3D, DirectionalLight, HudBar, HudOverlay, Material3D, Mesh3D, MeshShape3D,
        PointLight, PostProcessPatch, PostProcessSettings, SceneCommand, ScenePlugin, Shape2D,
        Sprite2D,
    };
    pub use phi_script::{ScriptPlugin, ScriptRuntime};
}
