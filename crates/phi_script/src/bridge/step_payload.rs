use crate::script_phase::ScriptPhase;
use crate::wire_animation::{WireAnimatorData, WireAnimatorUpdate};
use crate::wire_audio::WireAudio;
use crate::wire_body_pose::{WireBodyPose2D, WireBodyPose3D};
use crate::wire_display::WireDisplay;
use crate::wire_interpolated_pose::{WireInterpolatedPose2D, WireInterpolatedPose3D};
use crate::wire_main_views::WireMainViews;
use crate::wire_marker_event::WireMarkerEvent;
use crate::wire_particles::{WireParticles, WireParticlesUpdate};
use crate::wire_physics_data::WirePhysicsData;
use crate::wire_physics_event::WirePhysicsEvent;
use crate::wire_prefab::WirePrefabs;
use crate::wire_render_data::WireRenderData;
use crate::wire_saves::WireSaves;
use crate::wire_transforms::{TransformUpdate, WireTransform2D, WireTransform3D};
use crate::wire_vibration::WireVibration;
use crate::wire_viewport::WireViewport;
use phi_core::{Entity, EntityHashMap, Name, PauseReason, Tag, Transform2D, Transform3D, World};
use phi_input::InputSnapshot;
use phi_scene::{ancestors, descendants, Hidden, SceneError, ScriptComponents};
use phi_storage::SettingsState;
use phi_ui::UiEvent;
use serde::Serialize;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, Serialize)]
pub struct WireScriptAttachment<'a> {
    pub component: &'a str,
    pub props: &'a serde_json::Map<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
pub struct WireEntity<'a> {
    pub id: i64,
    pub parent: Option<i64>,
    pub name: Option<&'a str>,
    pub tag: Option<&'a str>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hidden: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animator: Option<WireAnimatorData>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub particles: Option<WireParticles>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform2d: Option<WireTransform2D>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transform3d: Option<WireTransform3D>,
    #[serde(flatten)]
    pub render: WireRenderData,
    #[serde(flatten)]
    pub(crate) physics: WirePhysicsData<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<WireScriptAttachment<'a>>,
}

#[derive(Debug, Serialize)]
pub struct StepPayload<'a> {
    pub phase: ScriptPhase,
    pub dt: f32,
    pub fixed_dt: f32,
    pub fixed_fraction: f32,
    pub interpolation_enabled: bool,
    pub elapsed: f64,
    pub frame: u64,
    pub paused: bool,
    pub pause_reason: Option<PauseReason>,
    pub input: InputSnapshot,
    pub viewport: WireViewport,
    /// The element events of this frame. Only the update phase gets them, so that each
    /// event reaches the scripts once, also while the game is paused.
    pub ui_events: Vec<UiEvent>,
    /// The host can close the game, so `Game.quit()` works.
    pub can_quit: bool,
    pub collision_layers: Cow<'a, [String]>,
    pub views: WireMainViews,
    /// The current project sound paths until the scripts accept the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sound_paths: Option<&'a BTreeSet<String>>,
    /// The master volume, the buses and the sounds of the scripts. Rust sends them in the first
    /// step, after a change, after a step that applied an audio command, and again after a failed
    /// step.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) audio: Option<&'a WireAudio>,
    /// The save slots that changed since the last step that the scripts accepted. The first step
    /// has all slots.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) saves: Option<WireSaves<'a>>,
    /// The state of the last save of the settings.
    pub(crate) settings_save: SettingsState,
    pub(crate) vibration: WireVibration,
    /// The display, until the scripts accept the change.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) display: Option<WireDisplay>,
    /// The current data of the entities that the scripts have not accepted, in tree order.
    pub new_entities: Vec<WireEntity<'a>>,
    pub image_sizes: Cow<'a, BTreeMap<String, [u32; 2]>>,
    pub(crate) prefabs: Option<WirePrefabs<'a>>,
    pub(crate) asset_states: &'a [crate::asset_states::WireAssetState],
    pub(crate) animation_models: Option<&'a crate::animation_catalog::WireAnimationModels>,
    pub animator_updates: Vec<WireAnimatorUpdate>,
    /// The particles of the entities whose particles changed, by ID.
    pub particles_updates: Vec<WireParticlesUpdate>,
    /// The rigs that changed since the scripts accepted them, by the ID of the model.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rig_updates: Vec<crate::wire_rig::WireRigUpdate>,
    pub(crate) world_links: &'a [crate::wire_transforms::WorldLink],
    pub(crate) local_transforms: &'a [TransformUpdate],
    /// The components that other tools changed after the scripts last had them.
    pub(crate) entity_updates: Vec<crate::script_copies::WireEntityUpdate<'a>>,
    /// The entities whose 3D transform the scripts read on demand in this phase.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) local_reads: Vec<i64>,
    pub(crate) stale_tree: bool,
    pub(crate) removed_ids: &'a [i64],
    pub(crate) parent_updates: &'a [crate::transform_sync::ParentUpdate],
    pub body_poses: Vec<WireBodyPose3D>,
    pub body_poses_2d: Vec<WireBodyPose2D>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub physics_events: Vec<WirePhysicsEvent>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marker_events: Vec<WireMarkerEvent<'a>>,
    pub interpolated_poses: Vec<WireInterpolatedPose3D>,
    pub interpolated_poses_2d: Vec<WireInterpolatedPose2D>,
    pub rejected_spawns: &'a [i64],
    /// Entities removed without a script despawn since the last accepted step.
    /// This also includes spawns that Rust refused for a reason other than physics.
    pub dead_ids: &'a [i64],
    /// The last step failed, so the world may not have its changes.
    pub last_step_failed: bool,
}

/// Gives each new entity an ID in tree order. Returns the data of IDs after `last_accepted_id`.
/// Entities that scripts add have IDs below zero, so this does not include them.
pub fn serialize_world_entities<'a>(
    world: &'a World,
    world_to_js: &mut EntityHashMap<i64>,
    js_to_world: &mut HashMap<i64, Entity>,
    next_world_js_id: &mut i64,
    last_accepted_id: i64,
) -> Result<Vec<WireEntity<'a>>, SceneError> {
    let entities = world.entities();
    if entities.iter().all(|entity| {
        world_to_js
            .get(entity)
            .is_some_and(|&id| id <= last_accepted_id)
    }) {
        return Ok(Vec::new());
    }

    let mut out = Vec::new();
    let roots = entities
        .into_iter()
        .filter(|&entity| ancestors(world, entity).next().is_none());
    let tree_order = roots.flat_map(|root| std::iter::once(root).chain(descendants(world, root)));
    for entity in tree_order {
        let js_id = *world_to_js.entry(entity).or_insert_with(|| {
            let assigned = *next_world_js_id;
            *next_world_js_id += 1;
            js_to_world.insert(assigned, entity);
            assigned
        });
        if js_id <= last_accepted_id {
            continue;
        }

        let transform2d = world
            .get_component::<Transform2D>(entity)
            .map(WireTransform2D::from);
        let transform3d = world
            .get_component::<Transform3D>(entity)
            .map(WireTransform3D::from);
        let scripts = world
            .get_component::<ScriptComponents>(entity)
            .map(|sc| {
                sc.0.iter()
                    .map(|a| WireScriptAttachment {
                        component: a.component.as_str(),
                        props: &a.props,
                    })
                    .collect()
            })
            .unwrap_or_default();

        let parent = ancestors(world, entity)
            .next()
            .and_then(|parent| world_to_js.get(&parent).copied());
        out.push(WireEntity {
            id: js_id,
            parent,
            name: world.get_component::<Name>(entity).map(|n| n.0.as_str()),
            tag: world.get_component::<Tag>(entity).map(|t| t.0.as_str()),
            hidden: world.get_component::<Hidden>(entity).is_some(),
            animator: WireAnimatorData::read_new(world, entity)?,
            particles: WireParticles::read(world, entity),
            transform2d,
            transform3d,
            render: WireRenderData::from_world(world, entity)?,
            physics: WirePhysicsData::from_world(world, entity),
            scripts,
        });
    }
    Ok(out)
}
