//! Text-first 2D & 3D scene schema, lighting/post-processing components, and unified command bus.

mod animation_clip;
mod animation_command;
mod animation_error;
mod animation_layer;
mod animation_layer_command;
mod animation_layer_state;
mod animation_marker_command;
mod animation_target;
mod animator;
mod animator_file;
mod animator_markers;
mod animator_markers_state;
mod animator_state;
mod attachment_origin;
mod bone_attachment;
mod bone_mask;
mod bone_path_id;
mod bone_track;
mod burst_particles_args;
mod camera_limits;
mod clip_markers;
mod clip_plane;
mod clock_span;
mod cloth_command;
mod cloth_error;
mod command;
mod components;
mod components_command;
mod cube_map;
mod cube_map_loader;
mod cube_map_path;
mod debug_line_source;
mod debug_lines;
mod effect_emitter_names;
mod effect_loader;
mod effect_path;
mod emitter_status;
mod entity_node;
mod environment;
mod environment_patch;
mod environment_update;
mod expanded_prefab_node;
mod export_siblings;
mod fading_clip;
mod file_path;
mod game_material;
mod game_material_loader;
mod game_shader_loader;
mod game_shader_source;
mod gltf_bone_names;
mod gltf_clip_names;
mod gltf_loader;
mod hidden;
mod hierarchy;
mod image_asset;
mod image_loader;
mod image_mips;
mod image_path;
mod image_sampler;
mod imported_model_node;
mod interpolation;
mod kept_cloth;
mod keyframes;
mod layer_names;
mod marker_check;
mod marker_event;
mod marker_file_error;
mod material_3d;
mod material_kind;
mod material_kind_of;
mod material_params;
mod material_patch;
mod material_path;
mod mesh;
mod mesh_command;
mod mesh_component;
mod mesh_material;
mod model;
mod model_instance_node;
mod model_path;
mod model_placement;
mod model_placement_node;
mod model_report;
mod part_angles;
mod particle_action;
mod particle_draws;
mod particle_effect;
mod particle_seeds;
mod particle_tint;
mod particles;
mod particles_command;
mod particles_error;
mod particles_file;
mod particles_state;
mod passed_marker;
mod physics;
mod physics_command;
mod play_animation_args;
mod playback;
mod playing_clip;
mod prefab_component_override;
mod prefab_document;
mod prefab_export;
mod prefab_instance;
mod prefab_instance_node;
mod prefab_library;
mod prefab_placement;
mod prefab_rig;
mod prefab_rig_part;
mod prepared_attachments;
mod prepared_images;
mod prepared_meshes;
mod prepared_models;
mod present;
mod ragdoll_command;
mod ragdoll_error;
mod ragdoll_state;
mod render_pose_3d;
mod render_texture_size;
mod render_textures;
mod rig_check;
mod rig_cloth_check;
mod rig_file_error;
mod rig_placement;
mod rig_reload;
mod scene_document;
mod scene_file;
mod scene_json;
mod scene_library;
mod scene_load_error;
mod scene_node;
mod scene_nodes;
mod scene_revision;
mod scene_source;
mod scene_upgrade;
mod screen_effects;
mod script_props;
mod set_animation_layer_args;
mod set_animation_markers_args;
mod set_cloth_args;
mod set_particle_emitter_args;
mod set_particles_args;
mod set_physics_rig;
mod shadow_markers;
mod skin;
mod skinned_mesh;
mod sky;
mod sky_light_file;
mod sky_state;
mod snapshot;
mod spot_light;
mod spot_light_command;
mod sprite;
mod sprite_asset_error;
mod stop_animation_args;
mod texture_camera;
mod texture_camera_2d;
mod texture_camera_3d;
mod texture_link;
mod tonemap;
mod transform_2d_override;
mod transform_3d_override;
mod view_layer;
mod view_layer_names;
mod view_layer_selection;
mod world_transform;

pub use animation_clip::AnimationClip;
pub use animation_command::animator_state;
pub use animation_error::AnimationError;
pub use animation_layer::AnimationLayer;
pub use animation_layer_state::AnimationLayerState;
pub use animation_target::{rest_transform, AnimationTarget};
pub use animator::Animator;
pub use animator_file::{AnimatorFile, ClipMarkerTimes, MarkerTimes};
pub use animator_markers::{AnimatorMarkers, MarkerFile, MarkerSource};
pub use animator_markers_state::{animator_markers, AnimatorMarkersState, MarkerSourceState};
pub use animator_state::AnimatorState;
pub use bone_attachment::BoneAttachment;
pub use bone_mask::BoneMask;
pub use bone_path_id::BonePathId;
pub use bone_track::BoneTrack;
pub use burst_particles_args::BurstParticlesArgs;
pub use camera_limits::{CameraLimitError, CameraLimits, CAMERA_LIMITS};
pub use clip_markers::{ClipMarker, ClipMarkers};
pub use clip_plane::{ClipPlane, ClipPlaneError};
pub use clock_span::ClockSpan;
pub use cloth_command::live_cloth;
pub use cloth_error::ClothError;
pub use command::{
    apply_scene_command, CommandQueue, PostProcessPatch, SceneCommand, SceneCommandResult,
    SceneError, SpawnEntityArgs, SpawnMesh3DArgs, UpdateEntityArgs,
};
pub use components::{
    Camera2D, Camera2DFile, Camera3D, Camera3DFile, DirectionalLight, DirectionalLightData,
    DirectionalLightFile, Material3D, Mesh3D, MeshShape3D, PointLight, PointLightData,
    PointLightFile, PostProcessSettings, ScriptAttachment, ScriptComponents, Shape2D, Sprite2D,
};
pub use cube_map::CubeMap;
pub use cube_map_loader::CubeMapLoader;
pub use cube_map_path::CubeMapPath;
pub use debug_line_source::DebugLineSource;
pub use debug_lines::{DebugLine2D, DebugLine3D, DebugLines};
pub use effect_emitter_names::effect_emitter_names;
pub use effect_loader::EffectLoader;
pub use effect_path::EffectPath;
pub use emitter_status::EmitterStatus;
pub use entity_node::EntityNode;
pub use environment::{serialize_live_lighting, Environment};
pub use environment_patch::EnvironmentPatch;
pub use environment_update::EnvironmentUpdate;
pub use expanded_prefab_node::ExpandedPrefabNode;
pub use fading_clip::FadingClip;
pub use file_path::{FileAsset, FilePath};
pub use game_material::{GameMaterial, MaterialPass, PassCull};
pub use game_material_loader::{GameMaterialLoader, MaterialShaderUse};
pub use game_shader_loader::GameShaderLoader;
pub use game_shader_source::GameShaderSource;
pub use gltf_bone_names::gltf_bone_names;
pub use gltf_clip_names::{gltf_clip_names, GltfClipNamesError};
pub use gltf_loader::{inspect_gltf, inspect_gltf_with_reader, GltfLoader};
pub use hidden::{set_hidden, visible_in_tree, visible_in_tree_now, Hidden};
pub use hierarchy::{
    ancestors, descendants, despawn_tree, set_parent, ChildOf, Children, HierarchyError,
    KeepTransform, TransformKind,
};
pub use image_asset::Image;
pub use image_loader::ImageLoader;
pub use image_path::ImagePath;
pub use image_sampler::{ImageSampler, ImageSampling, ImageWrap};
pub use interpolation::Interpolation;
pub use keyframes::Keyframes;
pub use layer_names::{LayerNames, LayerNamesError};
pub use marker_event::{MarkerEvent, MarkerEvents};
pub use marker_file_error::{MarkerFileError, MarkerProblem};
pub use material_3d::{
    AlphaMode, InvalidNormalScale, InvalidOcclusionStrength, Material, MaterialFile, TextureMapping,
};
pub use material_kind::MaterialKind;
pub use material_kind_of::material_kind_of;
pub use material_params::{MaterialParamValue, MaterialParams};
pub use material_patch::{MaterialPatch, MaterialPatchError};
pub use material_path::{DefaultMaterial, MaterialPath, MeshMaterialChoice, StandardMaterial};
pub use mesh::Mesh;
pub use mesh_component::{MeshFile, MeshFileSource, MeshPath, MeshSource3D};
pub use mesh_material::MeshMaterialParams;
pub use model::{Model, ModelNode, ModelPrimitive};
pub use model_instance_node::{ModelInstance, ModelInstanceNode};
pub use model_path::ModelPath;
pub use model_placement::spawn_model;
pub use model_report::{
    ModelBoneReport, ModelClipReport, ModelInterpolationReport, ModelMeshReport, ModelReport,
    ModelRootMotionReport, ModelSceneReport, ModelSkinReport,
};
pub use part_angles::{part_angles, swing_twist_degrees, PartAngleState, PartAngles};
pub use particle_action::ParticleAction;
pub use particle_draws::{
    ParticleDraw, ParticleDraws, ParticleInstance, ParticleLook, ParticlePlace, ParticleQuadKind,
};
pub use particle_effect::{
    EmissionShape, EmitterDesc, EmitterPatch, LifeValue, ParticleBlend, ParticleBurst,
    ParticleCurve, ParticleDrawKind, ParticleEffect, ParticleFlipbook, ParticleGradient,
    ParticleRange, ParticleShape, ParticleSpace,
};
pub use particle_seeds::ParticleSeeds;
pub use particles::{effect_load_error, entity_error, patched_emitters, Particles};
pub use particles_error::ParticlesError;
pub use particles_file::ParticlesFile;
pub use particles_state::ParticlesState;
pub use passed_marker::{passed_markers, PassedMarker};
pub use phi_asset::{ProjectPath, ProjectPathError};
pub use phi_json::{parse as parse_json_file, JsonError as JsonFileError};
pub use phi_names::nearest_name;
pub use physics::{
    drive_pose, has_interpolated_body_2d, has_interpolated_body_3d, has_owned_pose_history_3d,
    has_root_body_2d, has_root_body_3d, joined_body, joint_fields, joint_pose_now,
    physics_dimension, update_joint_rests, BlendBack, BlendFrom, Body, BodyImpulse2D,
    BodyImpulse3D, BodyImpulses2D, BodyImpulses3D, BodyKind, BodyPose2D, BodyPose3D, BodyPoses2D,
    BodyPoses3D, CharacterBody, CharacterSettingsError, ClipPose, ClothBody, ClothBodyPiece,
    ClothEnabled, ClothPatch, ClothPieceFile, ClothPin, Collider2D, Collider3D, ColliderShape2D,
    ColliderShape3D, CollisionExceptions, CollisionLayerNames, CollisionLayerNamesError,
    DriveSpace, HangingPart, InterpolatedPose2D, InterpolatedPose3D, Joint, JointDrive3D,
    JointFile, JointKind, JointKindName, JointPose, JointRest, MotionMode, NewRig,
    PhysicsDimension, PhysicsEvent, PhysicsEventKind, PhysicsEvents, PhysicsFields,
    PhysicsInterpolationEnabled, PhysicsRig, PhysicsRigFile, PhysicsTeleport2D, PhysicsTeleport3D,
    PoseOffset, PoweredPart, RagdollsEnabled, RigCloth, RigClothPiece, RigPart, RigPartFile,
    ScenePhysicsError,
};
pub use physics::{validate_collider_shape_2d, validate_collider_shape_3d};
pub use play_animation_args::PlayAnimationArgs;
pub use playback::Playback;
pub use playing_clip::PlayingClip;
pub use prefab_component_override::RootPropertyError;
pub use prefab_document::{PrefabDocument, PrefabNode};
pub use prefab_export::{export_prefab_instance, prefab_instance, PrefabExportError};
pub use prefab_instance::PrefabInstance;
pub use prefab_instance_node::PrefabInstanceNode;
pub use prefab_library::{check_prefab_file, PrefabLibrary, PrefabLibraryError};
pub use prefab_placement::{spawn_prefab, PrefabPlacementError};
pub use prefab_rig::PrefabRig;
pub use prefab_rig_part::PrefabRigPart;
pub use prepared_attachments::BoneAttachmentError;
pub use ragdoll_error::RagdollError;
pub use ragdoll_state::{ragdoll_state, ragdoll_state_of_parts, rig_part_bones, RagdollState};
pub use render_pose_3d::RenderPose3D;
pub use render_texture_size::{RenderTextureSize, RenderTextureSizeError};
pub use render_textures::{RenderTextureId, RenderTextures, RenderTexturesError};
pub use rig_file_error::{rig_source_state, set_rig_file_error, RigFileErrors};
pub use rig_reload::{reload_prefab_rigs, reload_scene_rigs};
pub use scene_document::{
    export_scene, load_scene_into_world, PreparedScene, SceneDocument, SceneLoaded,
    ScenePrepareError,
};
pub use scene_file::{check_scene_file, SceneFileError};
pub use scene_json::{parse_prefab_json, parse_scene_json};
pub use scene_library::{SceneLibrary, SceneLibraryError};
pub use scene_load_error::SceneLoadError;
pub use scene_node::SceneNode;
pub use scene_revision::SceneRevision;
pub use scene_source::SceneSourcePath;
pub use scene_upgrade::{PHYSICS_RIG_SCENE_VERSION, SCENE_VERSION};
pub use screen_effects::{EnvironmentFile, ProjectScreenEffects, ScreenEffects, ScreenStage};
pub use set_animation_layer_args::SetAnimationLayerArgs;
pub use set_animation_markers_args::SetAnimationMarkersArgs;
pub use set_cloth_args::SetClothArgs;
pub use set_particle_emitter_args::SetParticleEmitterArgs;
pub use set_particles_args::SetParticlesArgs;
pub use shadow_markers::{NotShadowCaster, NotShadowReceiver, ShadowMarkerPatch};
pub use skin::{Skin, MAX_JOINTS};
pub use skinned_mesh::SkinnedMesh3D;
pub use sky::{Sky, SkyFile};
pub use sky_light_file::SkyLightFile;
pub use sky_state::SkyState;
pub use snapshot::{snapshot_entities, snapshot_tree, EntitySnapshot, TreeSnapshot};
pub use stop_animation_args::StopAnimationArgs;
pub use texture_camera::TextureCameraError;
pub use texture_camera_2d::{TextureCamera2D, TextureCamera2DFile};
pub use texture_camera_3d::{CameraClear, TextureCamera, TextureCamera3D, TextureCamera3DFile};
pub use texture_link::{
    RenderTextureName, TextureFileLink, TextureLink, TextureLinkError, TexturePath,
};
pub use view_layer::{ViewLayer, ViewLayerError};
pub use view_layer_names::{view_layer_names, ViewLayerNames, ViewLayerNamesError};
pub use view_layer_selection::{LayerMask, ViewLayerSelection};
pub use world_transform::{
    has_zero_scale_in_2d_chain, invertible_parent_transform_2d, invertible_parent_transform_3d,
    mirrored_angle, mirrored_rotation, pose_below_3d, propagate_transforms,
    render_local_transform_3d, render_world_transform_2d, render_world_transform_3d,
    set_world_position_2d, set_world_position_3d, world_transform_2d, world_transform_3d,
    GlobalTransform2D, GlobalTransform3D, SingularParentTransform2D, SingularParentTransform3D,
    WorldPosition,
};

pub use components_command::{ComponentFile, SetComponentsArgs};
pub use mesh_command::MeshLinks;
pub use spot_light::{SpotLight, SpotLightFile};
pub use spot_light_command::{SetSpotLightArgs, SpawnSpotLightArgs};
pub use sprite::{ImageFilter, ImageRegion, Sprite, SpriteFile};
pub use sprite_asset_error::SpriteAssetError;
pub use transform_2d_override::Transform2DOverride;
pub use transform_3d_override::Transform3DOverride;

pub use tonemap::Tonemap;

use phi_core::{App, Plugin, Stage};

/// Core scene plugin registering 2D/3D cameras, lighting, the environment, post-process settings,
/// draining queued `SceneCommand` mutations each `PreUpdate`, and calculating the world
/// transforms each `PostUpdate`.
pub struct ScenePlugin;

impl Plugin for ScenePlugin {
    fn name(&self) -> &'static str {
        "phi_scene"
    }

    fn build(&self, app: &mut App) {
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(ImageLoader);
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(GltfLoader);
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(GameShaderLoader);
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(GameMaterialLoader);
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(EffectLoader);
        app.world
            .resource_or_default::<phi_asset::AssetServer>()
            .add_loader(CubeMapLoader);
        app.insert_resource(Camera2D::default());
        app.insert_resource(Camera3D::default());
        app.insert_resource(DirectionalLight::default());
        app.insert_resource(Environment::default());
        app.insert_resource(PostProcessSettings::default());
        app.insert_resource(CommandQueue::default());
        app.world.resource_or_default::<CollisionLayerNames>();
        app.world.resource_or_default::<ViewLayerNames>();
        app.world.resource_or_default::<RenderTextures>();
        app.add_system(Stage::PreUpdate, |world| {
            let commands = {
                let Some(q) = world.get_resource_mut::<CommandQueue>() else {
                    return;
                };
                std::mem::take(&mut q.pending)
            };
            for cmd in commands {
                if let Err(error) = apply_scene_command(world, cmd) {
                    world.send_event(error);
                }
            }
        });
        app.add_system(Stage::PostUpdate, propagate_transforms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use phi_core::World;

    #[test]
    fn command_bus_handles_2d_and_3d_entities() {
        let mut world = World::new();
        let r2 = apply_scene_command(
            &mut world,
            SceneCommand::SpawnEntity(SpawnEntityArgs {
                name: Some("hero".into()),
                tag: Some("player".into()),
                parent: None,
                x: 1.0,
                y: 2.0,
                z: 0.5,
                rotation: 0.0,
                scale_x: 1.5,
                scale_y: 1.5,
                color: [0.1, 0.9, 1.0, 1.0],
                emissive: 2.5,
                shape: Shape2D::Triangle,
                shape_half_size: 1.0,
            }),
        )
        .unwrap();

        let r3 = apply_scene_command(
            &mut world,
            SceneCommand::SpawnMesh3D(SpawnMesh3DArgs {
                name: Some("crystal".into()),
                tag: Some("prop".into()),
                parent: None,
                position: [0.0, 2.0, 0.0],
                scale: [1.0, 1.5, 1.0],
                shape: MeshShape3D::Pyramid,
                albedo: [0.1, 0.95, 1.0, 1.0],
                metallic: 0.2,
                roughness: 0.2,
                emissive_strength: 3.5,
                point_light_radius: Some(12.0),
            }),
        )
        .unwrap();

        assert!(matches!(r2, SceneCommandResult::Spawned { .. }));
        assert!(matches!(r3, SceneCommandResult::Spawned { .. }));

        let doc = export_scene(&world).unwrap();
        assert_eq!(doc.entities.len(), 2);
    }
}
