use crate::apply_display::ApplyDisplayCommand;
use crate::wire_audio::{PlaySoundCommand, SetBusCommand, StopBusCommand};
use crate::wire_prefab::SpawnPrefabCommand;
use crate::wire_render_data::WireRenderData;
use crate::wire_saves::{DeleteSaveCommand, MarkSaveDamagedCommand, WriteSaveCommand};
use crate::wire_transforms::{WireTransform2D, WireTransform3D};
use crate::wire_ui_create::WireUiCreate;
use phi_core::{Vec2, Vec3};
use phi_input::CursorMode;
use phi_scene::{
    ClothPatch, EnvironmentPatch, PhysicsFields, ShadowMarkerPatch, Tonemap, ViewLayerSelection,
};
use phi_ui::ElementId;
use serde::Deserialize;
use serde_json::{Map, Value};

#[derive(Debug, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RuntimeCommand {
    PlayAnimation(Value),
    SetAnimationLayer(Value),
    StopAnimation(Value),
    SetParticles(Value),
    ClearParticles(Value),
    SetParticleEmitter(Value),
    BurstParticles(Value),
    Spawn {
        local_id: i64,
        parent: Option<i64>,
        #[serde(default)]
        name: Option<String>,
        #[serde(default)]
        tag: Option<String>,
        #[serde(default)]
        hidden: bool,
        #[serde(default)]
        transform2d: Option<WireTransform2D>,
        #[serde(default)]
        transform3d: Option<WireTransform3D>,
        #[serde(flatten)]
        render: WireRenderData,
        #[serde(flatten)]
        physics: PhysicsFields,
        /// The `particles` field of a scene file.
        #[serde(default)]
        particles: Option<Value>,
    },
    SpawnPrefab(SpawnPrefabCommand),
    SyncEntity {
        id: i64,
        /// Only when a script changed `visible`.
        #[serde(default)]
        hidden: Option<bool>,
        #[serde(default)]
        transform2d: Option<WireTransform2D>,
        #[serde(default)]
        transform3d: Option<WireTransform3D>,
        #[serde(flatten)]
        render: WireRenderData,
        #[serde(flatten)]
        physics: PhysicsFields,
    },
    ResetInterpolation {
        id: i64,
    },
    ApplyImpulse {
        id: i64,
        impulse: [f32; 3],
        #[serde(default)]
        at: Option<[f32; 3]>,
    },
    #[serde(rename = "apply_impulse_2d")]
    ApplyImpulse2D {
        id: i64,
        impulse: [f32; 2],
        #[serde(default)]
        at: Option<[f32; 2]>,
    },
    StartRagdoll {
        id: i64,
        #[serde(default)]
        from: Option<String>,
        #[serde(default)]
        strength: f32,
    },
    StopRagdoll {
        id: i64,
        blend: f32,
    },
    SetCloth {
        id: i64,
        cloth: String,
        #[serde(default)]
        enabled: Option<bool>,
        #[serde(default)]
        set: Option<ClothPatch>,
        #[serde(default)]
        reset: bool,
    },
    Despawn {
        id: i64,
    },
    SetParent {
        id: i64,
        parent: Option<i64>,
        keep_world: bool,
    },
    SetWorldPosition {
        id: i64,
        position2d: Option<Vec2>,
        position3d: Option<Vec3>,
    },
    SetShadowMarkers {
        id: i64,
        patch: ShadowMarkerPatch,
    },
    #[serde(rename = "set_camera_2d")]
    SetCamera2d {
        x: f32,
        y: f32,
        #[serde(default)]
        half_height: Option<f32>,
        #[serde(default)]
        layers: Option<ViewLayerSelection>,
    },
    #[serde(rename = "set_camera_3d")]
    SetCamera3d {
        position: [f32; 3],
        target: [f32; 3],
        #[serde(default)]
        fov_y_degrees: Option<f32>,
        #[serde(default)]
        layers: Option<ViewLayerSelection>,
    },
    SetPostProcess {
        #[serde(default)]
        bloom_intensity: Option<f32>,
        #[serde(default)]
        saturation: Option<f32>,
        #[serde(default)]
        exposure: Option<f32>,
        #[serde(default)]
        tonemap: Option<Tonemap>,
        vignette: Option<f32>,
    },
    SetEnvironment {
        patch: EnvironmentPatch,
    },
    PlaySound(PlaySoundCommand),
    StopSound {
        id: u64,
        fade_seconds: f32,
    },
    SetSoundVolume {
        id: u64,
        volume: f32,
        seconds: f32,
    },
    SetAudioVolume {
        volume: f32,
    },
    SetBus(SetBusCommand),
    StopBus(StopBusCommand),
    Preload {
        paths: Vec<String>,
    },
    SetPaused {
        paused: bool,
    },
    SetCursor {
        mode: CursorMode,
        free_in_menus: bool,
    },
    /// A pulse with the levels of the two motors. The SDK changes one strength into two levels.
    Vibrate {
        low: f32,
        high: f32,
        seconds: f32,
    },
    StopVibration,
    /// The vibration strength of the player.
    SetVibration {
        strength: f32,
    },
    SetTextScale {
        scale: f32,
    },
    WriteSave(WriteSaveCommand),
    DeleteSave(DeleteSaveCommand),
    MarkSaveDamaged(MarkSaveDamagedCommand),
    SaveSettings,
    ResetSettings,
    ApplyDisplay(ApplyDisplayCommand),
    ConfirmDisplay,
    RevertDisplay,
    Quit,
    ChangeScene {
        path: String,
    },
    UiCreate(WireUiCreate),
    UiUpdate {
        id: ElementId,
        props: Map<String, Value>,
    },
    UiRemove {
        id: ElementId,
    },
    Log {
        message: String,
    },
    LifecycleError {
        message: String,
    },
}

impl RuntimeCommand {
    pub(crate) fn is_audio(&self) -> bool {
        matches!(
            self,
            Self::PlaySound(_)
                | Self::StopSound { .. }
                | Self::SetSoundVolume { .. }
                | Self::SetAudioVolume { .. }
                | Self::SetBus(_)
                | Self::StopBus(_)
        )
    }

    /// The model of a start, a stop or a cloth change. The scripts change their copy of the rig
    /// at the call, so Rust sends the rig again after the step, also when it refused the command.
    pub(crate) fn rig_id(&self) -> Option<i64> {
        match self {
            Self::StartRagdoll { id, .. }
            | Self::StopRagdoll { id, .. }
            | Self::SetCloth { id, .. } => Some(*id),
            _ => None,
        }
    }

    /// The script ids of the entities that this command spawns.
    pub(crate) fn spawn_ids(&self) -> &[i64] {
        match self {
            Self::Spawn { local_id, .. } => std::slice::from_ref(local_id),
            Self::SpawnPrefab(command) => command.local_ids(),
            _ => &[],
        }
    }
}
