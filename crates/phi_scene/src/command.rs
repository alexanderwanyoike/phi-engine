use phi_core::{
    normalized_rotation, Color, Entity, Name, Quat, Tag, Transform2D, Transform3D, Vec2, Vec3,
    World,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::components::{
    Camera2D, Camera2DFile, Camera3D, Camera3DFile, Material3D, Mesh3D, MeshShape3D, PointLight,
    PostProcessSettings, Shape2D, Sprite2D,
};
use crate::{
    animation_command, animation_layer_command, components_command, despawn_tree,
    particles_command, physics_command, physics_dimension, set_parent, set_world_position_2d,
    set_world_position_3d, spot_light_command, AnimationError, AnimatorState, Body,
    BurstParticlesArgs, CharacterBody, Collider2D, Collider3D, Environment, EnvironmentPatch,
    HierarchyError, JointFile, KeepTransform, MaterialPatch, PhysicsDimension, PhysicsFields,
    PhysicsTeleport2D, PhysicsTeleport3D, PlayAnimationArgs, ScenePhysicsError,
    SetAnimationLayerArgs, SetComponentsArgs, SetParticleEmitterArgs, SetParticlesArgs,
    SetSpotLightArgs, ShadowMarkerPatch, SpawnSpotLightArgs, StopAnimationArgs, Tonemap,
    WorldPosition,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnEntityArgs {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    /// The transform is local to it.
    #[serde(default)]
    pub parent: Option<u64>,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub z: f32,
    #[serde(default)]
    pub rotation: f32,
    #[serde(default = "default_one")]
    pub scale_x: f32,
    #[serde(default = "default_one")]
    pub scale_y: f32,
    #[serde(default = "default_color")]
    pub color: [f32; 4],
    #[serde(default = "default_one")]
    pub emissive: f32,
    #[serde(default)]
    pub shape: Shape2D,
    #[serde(default = "default_one")]
    pub shape_half_size: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpawnMesh3DArgs {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
    /// The transform is local to it.
    #[serde(default)]
    pub parent: Option<u64>,
    #[serde(default)]
    pub position: [f32; 3],
    #[serde(default = "default_scale3")]
    pub scale: [f32; 3],
    #[serde(default)]
    pub shape: MeshShape3D,
    #[serde(default = "default_color")]
    pub albedo: [f32; 4],
    #[serde(default = "default_metallic")]
    pub metallic: f32,
    #[serde(default = "default_roughness")]
    pub roughness: f32,
    #[serde(default)]
    pub emissive_strength: f32,
    #[serde(default)]
    pub point_light_radius: Option<f32>,
}

fn default_one() -> f32 {
    1.0
}

fn default_color() -> [f32; 4] {
    [1.0, 1.0, 1.0, 1.0]
}

fn default_scale3() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

fn default_metallic() -> f32 {
    0.2
}

fn default_roughness() -> f32 {
    0.4
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateEntityArgs {
    pub id: u64,
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
    #[serde(default)]
    pub z: Option<f32>,
    #[serde(default)]
    pub rotation: Option<f32>,
    #[serde(default)]
    pub rotation3d: Option<[f32; 4]>,
    #[serde(default)]
    pub scale_x: Option<f32>,
    #[serde(default)]
    pub scale_y: Option<f32>,
    #[serde(default)]
    pub color: Option<[f32; 4]>,
    #[serde(default)]
    pub emissive: Option<f32>,
    #[serde(default)]
    pub shape: Option<Shape2D>,
    #[serde(default)]
    pub shape_half_size: Option<f32>,
    #[serde(default)]
    pub visible: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<MaterialPatch>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct PostProcessPatch {
    pub tonemap: Option<Tonemap>,
    pub bloom_enabled: Option<bool>,
    pub bloom_threshold: Option<f32>,
    pub bloom_intensity: Option<f32>,
    pub bloom_knee: Option<f32>,
    pub exposure: Option<f32>,
    pub saturation: Option<f32>,
    pub vibrance: Option<f32>,
    pub contrast: Option<f32>,
    #[serde(default, deserialize_with = "deserialize_optional_vignette")]
    pub vignette: Option<f32>,
}

impl PostProcessPatch {
    pub fn apply(&self, pp: &mut PostProcessSettings) -> Result<(), SceneError> {
        if let Some(value) = self.vignette {
            validate_vignette(f64::from(value))?;
        }
        if let Some(tonemap) = self.tonemap {
            pp.tonemap = tonemap;
        }
        if let Some(v) = self.bloom_enabled {
            pp.bloom_enabled = v;
        }
        if let Some(v) = self.bloom_threshold {
            pp.bloom_threshold = v;
        }
        if let Some(v) = self.bloom_intensity {
            pp.bloom_intensity = v;
        }
        if let Some(v) = self.bloom_knee {
            pp.bloom_knee = v;
        }
        if let Some(v) = self.exposure {
            pp.exposure = v;
        }
        if let Some(v) = self.saturation {
            pp.saturation = v;
        }
        if let Some(v) = self.vibrance {
            pp.vibrance = v;
        }
        if let Some(v) = self.contrast {
            pp.contrast = v;
        }
        if let Some(v) = self.vignette {
            pp.vignette = v;
        }
        Ok(())
    }
}

/// Unified mutation command shared by Visual Editor, RPC server, MCP adapter, and scripts.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SceneCommand {
    PlayAnimation(PlayAnimationArgs),
    SetAnimationLayer(SetAnimationLayerArgs),
    StopAnimation(StopAnimationArgs),
    SetAnimationMarkers(crate::SetAnimationMarkersArgs),
    SetParticles(SetParticlesArgs),
    ClearParticles {
        id: u64,
    },
    SetParticleEmitter(Box<SetParticleEmitterArgs>),
    /// Turns a piece of cloth of the model `id` on or off, or changes its values.
    SetCloth(Box<crate::SetClothArgs>),
    BurstParticles(BurstParticlesArgs),
    SpawnEntity(SpawnEntityArgs),
    SpawnMesh3D(SpawnMesh3DArgs),
    SpawnSpotLight(SpawnSpotLightArgs),
    SetSpotLight(SetSpotLightArgs),
    /// Puts whole components on an entity. `UpdateEntity` changes some fields of components that
    /// the entity has.
    SetComponents(SetComponentsArgs),
    /// Adds, changes or removes the body. `SetPhysics` can only add and change.
    SetBody {
        id: u64,
        body: Option<Body>,
    },
    #[serde(rename = "set_collider2d")]
    SetCollider2D {
        id: u64,
        collider: Option<Collider2D>,
    },
    #[serde(rename = "set_collider3d")]
    SetCollider3D {
        id: u64,
        collider: Option<Collider3D>,
    },
    SetCharacterBody {
        id: u64,
        character_body: Option<CharacterBody>,
    },
    /// Adds, changes or removes the joint of a body. A new joint rests in the pose of this moment. A
    /// changed joint keeps its rest pose if `joint` gives no other.
    SetJoint {
        id: u64,
        joint: Option<Box<JointFile>>,
    },
    UpdateEntity(UpdateEntityArgs),
    SetShadowMarkers {
        id: u64,
        patch: ShadowMarkerPatch,
    },
    SetPhysics {
        id: u64,
        fields: Box<PhysicsFields>,
    },
    ResetPhysicsInterpolation {
        id: u64,
    },
    /// Makes each part of the physics rig of the model `id` a limp body that falls, or only the
    /// parts from the part on the bone `from` down. The bones keep their pose and the velocity of
    /// the last fixed step.
    StartRagdoll {
        id: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        from: Option<String>,
        /// From 0 to 1. A part with a strength above 0 drives toward its clip pose, and 0 is limp.
        /// A second start sets it on all started parts.
        #[serde(default, skip_serializing_if = "is_limp")]
        strength: f32,
    },
    /// Makes the started parts of the rig of the model `id` kinematic, and blends their bones back
    /// to the clip in `blend` seconds. A stop in a blend can only make the blend shorter.
    StopRagdoll {
        id: u64,
        blend: f32,
    },
    /// Gives the model `id` a new rig, with the checks of a load. It stops the ragdoll at once,
    /// removes the parts and makes the new ones. The same rig changes nothing.
    SetPhysicsRig {
        id: u64,
        rig: crate::PhysicsRigFile,
    },
    /// `at` is a point in the world. Without it, the impulse acts at the centre of mass.
    ApplyImpulse {
        id: u64,
        impulse: Vec3,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Vec3>,
    },
    #[serde(rename = "apply_impulse_2d")]
    ApplyImpulse2D {
        id: u64,
        impulse: Vec2,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<Vec2>,
    },
    DespawnEntity {
        id: u64,
    },
    SetParent {
        id: u64,
        parent: Option<u64>,
        keep_world: bool,
        /// Physics takes the jump of the entity and the tree below it as a teleport. A script marks
        /// it itself, as for `SetWorldPosition`.
        #[serde(default)]
        teleport: bool,
    },
    SetWorldPosition {
        id: u64,
        position: WorldPosition,
        /// Resets the physics interpolation of a body, as `UpdateEntity` does. A script does this
        /// itself, because its move can also be a motion.
        #[serde(default)]
        teleport: bool,
    },
    SetPostProcess(PostProcessPatch),
    SetEnvironment(EnvironmentPatch),
    SetCamera2D {
        x: Option<f32>,
        y: Option<f32>,
        half_height: Option<f32>,
        #[serde(default)]
        layers: Option<crate::ViewLayerSelection>,
    },
    SetCamera3D {
        position: Option<[f32; 3]>,
        target: Option<[f32; 3]>,
        fov_y_degrees: Option<f32>,
        #[serde(default)]
        layers: Option<crate::ViewLayerSelection>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SceneCommandResult {
    Animation(AnimatorState),
    Markers(crate::AnimatorMarkersState),
    Spawned { id: u64 },
    Updated { id: u64 },
    Despawned { id: u64 },
    PostProcessUpdated(PostProcessSettings),
    EnvironmentUpdated(Box<crate::EnvironmentUpdate>),
    Camera2DUpdated(Camera2DFile),
    Camera3DUpdated(Camera3DFile),
}

#[derive(Debug, Error)]
pub enum SceneError {
    #[error(transparent)]
    CameraLimit(#[from] crate::CameraLimitError),
    #[error(transparent)]
    TextureLink(#[from] crate::TextureLinkError),
    #[error(transparent)]
    MaterialPatch(#[from] crate::MaterialPatchError),
    #[error(transparent)]
    TextureCamera(#[from] crate::TextureCameraError),
    #[error(transparent)]
    ViewLayer(#[from] crate::ViewLayerError),
    #[error(transparent)]
    BoneAttachment(#[from] crate::BoneAttachmentError),
    #[error("entity {entity} is under imported node {parent}, which is not a bone of its live model tree")]
    UnrepresentableAttachmentParent { entity: u64, parent: u64 },
    #[error("entity {0} needs a 3D transform to export its bone attachment")]
    AttachmentWithoutTransform(u64),
    #[error("model root {0} needs a name to export its bone attachments")]
    UnnamedAttachmentModel(u64),
    #[error("more than one sibling model is named {0}; cannot export its bone attachments")]
    AmbiguousAttachmentModel(String),
    #[error("model {model} has more than one node named {bone}; cannot export an attachment to a later match")]
    AmbiguousExportBone { model: String, bone: String },
    #[error(transparent)]
    Animation(#[from] AnimationError),
    #[error(transparent)]
    Particles(#[from] crate::ParticlesError),
    #[error(transparent)]
    Ragdoll(#[from] crate::RagdollError),
    #[error(transparent)]
    Cloth(#[from] crate::ClothError),
    #[error("entity {id} is not an instance of prefab {path}")]
    NotPrefabInstance { id: u64, path: String },
    #[error("the world has no asset store for mesh {0}")]
    MeshAssetStore(String),
    #[error("the world has no asset store for material {0}")]
    MaterialAssetStore(String),
    #[error("the world has no path for material handle {0}")]
    UnknownMaterialHandle(u32),
    #[error("the world has no asset store for image {0}")]
    ImageAssetStore(String),
    #[error("the world has no asset store for effect {0}")]
    EffectAssetStore(String),
    #[error("the world has no path for effect handle {0}")]
    UnknownEffectHandle(u32),
    #[error("the world has no asset store for cube map {0}")]
    CubeMapAssetStore(String),
    #[error("the world has no path for cube map handle {0}")]
    UnknownCubeMapHandle(u32),
    #[error("mesh handle {0} has no path in the world asset store")]
    UnknownMeshHandle(u32),
    #[error("image handle {0} has no path in the world asset store")]
    UnknownImageHandle(u32),
    #[error("asset {0} is not ready")]
    AssetNotReady(String),
    #[error("the root rotation of model placement {0} must be finite and not zero")]
    InvalidModelRotation(String),
    #[error("the prepared model {0} does not belong to this world")]
    PreparedModelMismatch(String),
    #[error("the prepared mesh {0} does not belong to this world")]
    PreparedMeshMismatch(String),
    #[error("the prepared material {0} is from a different asset store")]
    PreparedMaterialMismatch(String),
    #[error("the prepared effect {0} is from a different asset store")]
    PreparedEffectMismatch(String),
    #[error("{0}: a material with alpha mode blend cannot have passes")]
    BlendedMaterialPasses(String),
    #[error(
        "{field}: {path} is a {kind} material. A mesh needs a material with \"kind\": \"mesh\"."
    )]
    ExpectedMesh {
        field: String,
        path: String,
        kind: crate::MaterialKind,
    },
    #[error(
        "{path} is a {kind} material. A screen effect needs a material with \"kind\": \"screen\"."
    )]
    ExpectedScreen {
        path: String,
        kind: crate::MaterialKind,
    },
    #[error(
        "environment.sky: {path} is a {kind} material. The sky needs a material with \"kind\": \"sky\"."
    )]
    ExpectedSky {
        path: String,
        kind: crate::MaterialKind,
    },
    #[error(transparent)]
    MeshAsset(#[from] phi_asset::AssetPathError),
    #[error("entity {0} does not exist or was despawned")]
    EntityNotFound(u64),
    #[error("vignette must be finite and non-negative, such as 0.14. It got {0}.")]
    InvalidVignette(f64),
    #[error("a 3D rotation must be finite and not zero")]
    InvalidRotation,
    #[error("sky_turn must be a finite number of radians, such as 1.5. It got {0}.")]
    InvalidSkyTurn(f32),
    #[error(transparent)]
    Hierarchy(#[from] crate::HierarchyError),
    #[error(transparent)]
    PrefabPlacement(#[from] crate::PrefabPlacementError),
    #[error(transparent)]
    Markers(Box<crate::MarkerFileError>),
    #[error(transparent)]
    SpriteAsset(#[from] crate::SpriteAssetError),
    #[error(transparent)]
    Physics(#[from] ScenePhysicsError),
    #[error("entity {0} needs a dynamic 3D body to receive an impulse")]
    ImpulseBody(u64),
    #[error("entity {0} needs a dynamic 2D body to receive an impulse")]
    ImpulseBody2D(u64),
    #[error("entity {0} needs a moving root body, a character below a parent or a dynamic body on an enabled joint to reset physics interpolation")]
    InterpolationBody(u64),
    #[error("entity {0} needs a moving root 2D body, a 2D character below a parent or a dynamic 2D body on an enabled joint to reset physics interpolation")]
    InterpolationBody2D(u64),
    #[error("entity {0} needs a moving root 3D body, a 3D character below a parent or a dynamic 3D body on an enabled joint to reset physics interpolation")]
    InterpolationBody3D(u64),
    #[error("entity {id} cannot receive an impulse under singular parent {parent}")]
    ImpulseParent { id: u64, parent: u64 },
    #[error("entity {0} needs a finite impulse")]
    ImpulseValue(u64),
    #[error("entity {0} needs a finite point for an impulse, such as the point of a ray hit")]
    ImpulsePoint(u64),
}

pub(crate) fn validate_vignette(value: f64) -> Result<f32, SceneError> {
    let strength = value as f32;
    if value >= 0.0 && strength.is_finite() {
        Ok(strength)
    } else {
        Err(SceneError::InvalidVignette(value))
    }
}

fn deserialize_optional_vignette<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Option<f32>, D::Error> {
    Option::<f64>::deserialize(input)?
        .map(validate_vignette)
        .transpose()
        .map_err(serde::de::Error::custom)
}

/// Queued commands drained each `PreUpdate` stage.
#[derive(Default)]
pub struct CommandQueue {
    pub pending: Vec<SceneCommand>,
}

impl CommandQueue {
    pub fn push(&mut self, cmd: SceneCommand) {
        self.pending.push(cmd);
    }
}

pub fn apply_scene_command(
    world: &mut World,
    cmd: SceneCommand,
) -> Result<SceneCommandResult, SceneError> {
    match cmd {
        SceneCommand::PlayAnimation(args) => animation_command::play(world, args),
        SceneCommand::SetAnimationLayer(args) => animation_layer_command::set_layer(world, args),
        SceneCommand::StopAnimation(args) => animation_layer_command::stop(world, args),
        SceneCommand::SetAnimationMarkers(args) => {
            crate::animation_marker_command::set_markers(world, args)
        }
        SceneCommand::SetParticles(args) => particles_command::set(world, args),
        SceneCommand::ClearParticles { id } => particles_command::clear(world, id),
        SceneCommand::SetParticleEmitter(args) => particles_command::set_emitter(world, *args),
        SceneCommand::SetCloth(args) => crate::cloth_command::set(world, *args),
        SceneCommand::BurstParticles(args) => particles_command::burst(world, args),
        SceneCommand::SetBody { id, body } => {
            physics_command::set_component(world, id, "body", body, |node, body| node.body = body)
        }
        SceneCommand::SetCharacterBody { id, character_body } => physics_command::set_component(
            world,
            id,
            "character_body",
            character_body,
            |node, character_body| node.character_body = character_body,
        ),
        SceneCommand::SetCollider2D { id, collider } => {
            physics_command::set_component(world, id, "collider2d", collider, |node, collider| {
                node.collider2d = collider
            })
        }
        SceneCommand::SetCollider3D { id, collider } => {
            physics_command::set_component(world, id, "collider3d", collider, |node, collider| {
                node.collider3d = collider
            })
        }
        SceneCommand::SetJoint { id, joint } => physics_command::set_joint(world, id, joint),
        SceneCommand::SpawnEntity(args) => {
            let sprite = Sprite2D {
                color: Color::rgba(args.color[0], args.color[1], args.color[2], args.color[3]),
                emissive: args.emissive,
                shape: args.shape,
                shape_half_size: args.shape_half_size,
                ..Default::default()
            };
            sprite.validate()?;
            let entity = spawn_under(world, args.parent)?;
            if let Some(name) = args.name {
                world.insert_component(entity, Name(name));
            }
            if let Some(tag) = args.tag {
                world.insert_component(entity, Tag(tag));
            }
            world.insert_component(
                entity,
                Transform2D {
                    position: Vec2::new(args.x, args.y),
                    rotation: args.rotation,
                    scale: Vec2::new(args.scale_x, args.scale_y),
                    z: args.z,
                },
            );
            world.insert_component(entity, sprite);
            Ok(SceneCommandResult::Spawned {
                id: entity.to_u64(),
            })
        }
        SceneCommand::SpawnMesh3D(args) => {
            let entity = spawn_under(world, args.parent)?;
            if let Some(name) = args.name {
                world.insert_component(entity, Name(name));
            }
            if let Some(tag) = args.tag {
                world.insert_component(entity, Tag(tag));
            }
            world.insert_component(
                entity,
                Transform3D {
                    position: Vec3::from_array(args.position),
                    rotation: Quat::IDENTITY,
                    scale: Vec3::from_array(args.scale),
                },
            );
            let albedo = Color::rgba(
                args.albedo[0],
                args.albedo[1],
                args.albedo[2],
                args.albedo[3],
            );
            let material = Material3D {
                albedo,
                metallic: args.metallic.clamp(0.0, 1.0),
                roughness: args.roughness.clamp(0.06, 1.0),
                emissive: albedo,
                emissive_strength: args.emissive_strength.max(0.0),
                ..Default::default()
            };
            world.insert_component(entity, Mesh3D::new(args.shape, material));
            if let Some(radius) = args.point_light_radius {
                world.insert_component(
                    entity,
                    PointLight::new(albedo, args.emissive_strength.max(1.5) * 4.0, radius),
                );
            }
            Ok(SceneCommandResult::Spawned {
                id: entity.to_u64(),
            })
        }
        SceneCommand::SpawnSpotLight(args) => spot_light_command::spawn(world, args),
        SceneCommand::SetSpotLight(args) => spot_light_command::set(world, args),
        SceneCommand::SetComponents(args) => components_command::set(world, args),
        SceneCommand::SetShadowMarkers { id, patch } => {
            let entity = Entity::from_u64(id);
            if !world.is_alive(entity) {
                return Err(SceneError::EntityNotFound(id));
            }
            patch.apply(world, entity);
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::UpdateEntity(args) => {
            let entity = Entity::from_u64(args.id);
            if !world.is_alive(entity) {
                return Err(SceneError::EntityNotFound(args.id));
            }
            let material = args
                .material
                .as_ref()
                .map(|patch| patch.load(world, args.id))
                .transpose()?;
            let rotation3d = if let Some(rotation) = args.rotation3d {
                Some(
                    normalized_rotation(Quat::from_array(rotation))
                        .ok_or(SceneError::InvalidRotation)?,
                )
            } else if world.get_component::<Transform3D>(entity).is_some() {
                args.rotation
                    .map(Quat::from_rotation_y)
                    .map(|rotation| {
                        normalized_rotation(rotation)
                            .map(|_| rotation)
                            .ok_or(SceneError::InvalidRotation)
                    })
                    .transpose()?
            } else {
                None
            };
            if let (Some(shape_half_size), Some(sprite)) = (
                args.shape_half_size,
                world.get_component::<Sprite2D>(entity),
            ) {
                Sprite2D {
                    shape_half_size,
                    ..*sprite
                }
                .validate()
                .map_err(|source| crate::SpriteAssetError::Entity {
                    entity: args.id,
                    source: Box::new(source),
                })?;
            }
            if let (Some(shape), Some(sprite)) =
                (args.shape, world.get_component::<Sprite2D>(entity))
            {
                if sprite.image.is_some() && shape != Shape2D::Quad {
                    return Err(crate::SpriteAssetError::Entity {
                        entity: args.id,
                        source: Box::new(crate::SpriteAssetError::ImageShape),
                    }
                    .into());
                }
            }
            let mut pose_changed_2d = false;
            if let Some(tr) = world.get_component_mut::<Transform2D>(entity) {
                let old = *tr;
                if let Some(x) = args.x {
                    tr.position.x = x;
                }
                if let Some(y) = args.y {
                    tr.position.y = y;
                }
                if let Some(z) = args.z {
                    tr.z = z;
                }
                if let Some(rot) = args.rotation {
                    tr.rotation = rot;
                }
                if let Some(sx) = args.scale_x {
                    tr.scale.x = sx;
                }
                if let Some(sy) = args.scale_y {
                    tr.scale.y = sy;
                }
                pose_changed_2d = old.position != tr.position || old.rotation != tr.rotation;
            }
            if pose_changed_2d {
                crate::physics::reset_interpolation_2d(world, entity);
            }
            let mut pose_changed_3d = false;
            if let Some(tr3) = world.get_component_mut::<Transform3D>(entity) {
                let old = *tr3;
                if let Some(x) = args.x {
                    tr3.position.x = x;
                }
                if let Some(y) = args.y {
                    tr3.position.y = y;
                }
                if let Some(z) = args.z {
                    tr3.position.z = z;
                }
                if let Some(rotation) = rotation3d {
                    tr3.rotation = rotation;
                }
                pose_changed_3d = old.position != tr3.position || old.rotation != tr3.rotation;
            }
            if pose_changed_3d {
                crate::physics::reset_interpolation_3d(world, entity);
            }
            if let Some(hidden) = args.hidden {
                crate::set_hidden(world, entity, hidden);
            }
            if let Some(sprite) = world.get_component_mut::<Sprite2D>(entity) {
                if let Some(c) = args.color {
                    sprite.color = Color::rgba(c[0], c[1], c[2], c[3]);
                }
                if let Some(emissive) = args.emissive {
                    sprite.emissive = emissive;
                }
                if let Some(shape) = args.shape {
                    sprite.shape = shape;
                }
                if let Some(shape_half_size) = args.shape_half_size {
                    sprite.shape_half_size = shape_half_size;
                }
                if let Some(visible) = args.visible {
                    sprite.visible = visible;
                }
            }
            if let Some(mesh) = world.get_component_mut::<Mesh3D>(entity) {
                if let Some(c) = args.color {
                    mesh.material.albedo = Color::rgba(c[0], c[1], c[2], c[3]);
                    mesh.material.emissive = mesh.material.albedo;
                }
                if let Some(em) = args.emissive {
                    mesh.material.emissive_strength = em.max(0.0);
                }
                if let Some(visible) = args.visible {
                    mesh.visible = visible;
                }
                if let Some(material) = material {
                    material.apply(&mut mesh.material);
                }
            }
            Ok(SceneCommandResult::Updated { id: args.id })
        }
        SceneCommand::SetPhysics { id, fields } => {
            let entity = Entity::from_u64(id);
            if !world.is_alive(entity) {
                return Err(SceneError::EntityNotFound(id));
            }
            fields.apply(world, entity)?;
            crate::physics::remove_unused_poses(world, entity);
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::ResetPhysicsInterpolation { id } => {
            let entity = Entity::from_u64(id);
            if !world.is_alive(entity) {
                return Err(SceneError::EntityNotFound(id));
            }
            let is_reset = crate::physics::reset_interpolation_2d(world, entity)
                || crate::physics::reset_interpolation_3d(world, entity);
            if !is_reset {
                return Err(match physics_dimension(world, entity) {
                    Some(PhysicsDimension::Two) => SceneError::InterpolationBody2D(id),
                    Some(PhysicsDimension::Three) => SceneError::InterpolationBody3D(id),
                    None => SceneError::InterpolationBody(id),
                });
            }
            crate::particles::reset_particle_paths(world, entity);
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::StartRagdoll { id, from, strength } => {
            crate::ragdoll_command::start(world, id, from.as_deref(), strength)
        }
        SceneCommand::StopRagdoll { id, blend } => crate::ragdoll_command::stop(world, id, blend),
        SceneCommand::SetPhysicsRig { id, rig } => {
            crate::set_physics_rig::set_physics_rig(world, id, rig)
        }
        SceneCommand::ApplyImpulse { id, impulse, at } => {
            crate::physics::apply_impulse_3d(world, id, impulse, at)?;
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::ApplyImpulse2D { id, impulse, at } => {
            crate::physics::apply_impulse_2d(world, id, impulse, at)?;
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::DespawnEntity { id } => {
            let entity = Entity::from_u64(id);
            if !despawn_tree(world, entity) {
                return Err(SceneError::EntityNotFound(id));
            }
            Ok(SceneCommandResult::Despawned { id })
        }
        SceneCommand::SetParent {
            id,
            parent,
            keep_world,
            teleport,
        } => {
            let entity = Entity::from_u64(id);
            let keep = if keep_world {
                KeepTransform::World
            } else {
                KeepTransform::Local
            };
            set_parent(world, entity, parent.map(Entity::from_u64), keep)?;
            if teleport {
                if world.get_component::<Transform2D>(entity).is_some() {
                    world.insert_component(entity, PhysicsTeleport2D);
                }
                if world.get_component::<Transform3D>(entity).is_some() {
                    world.insert_component(entity, PhysicsTeleport3D);
                }
            }
            // The local transform under a new parent is a jump of the world pose.
            if !keep_world {
                crate::particles::reset_particle_paths(world, entity);
            }
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::SetWorldPosition {
            id,
            position,
            teleport,
        } => {
            let entity = Entity::from_u64(id);
            match position {
                WorldPosition::TwoD(position) => set_world_position_2d(world, entity, position)?,
                WorldPosition::ThreeD(position) => set_world_position_3d(world, entity, position)?,
            }
            if teleport {
                crate::physics::reset_interpolation_2d(world, entity);
                crate::physics::reset_interpolation_3d(world, entity);
            }
            crate::particles::reset_particle_paths(world, entity);
            Ok(SceneCommandResult::Updated { id })
        }
        SceneCommand::SetPostProcess(patch) => {
            let mut pp = world
                .get_resource::<PostProcessSettings>()
                .copied()
                .unwrap_or_default();
            patch.apply(&mut pp)?;
            world.insert_resource(pp);
            Ok(SceneCommandResult::PostProcessUpdated(pp))
        }
        SceneCommand::SetEnvironment(patch) => {
            if let Some(turn) = patch.sky_turn.filter(|turn| !turn.is_finite()) {
                return Err(SceneError::InvalidSkyTurn(turn));
            }
            // Both parts resolve before either changes the world, so an error changes nothing.
            let light_file = patch
                .sky_light_file
                .as_ref()
                .map(|file| file.as_ref().map(|file| file.resolve(world)).transpose())
                .transpose()?;
            let new_sky = patch
                .sky
                .as_ref()
                .map(|sky| {
                    let sky = crate::Sky::load(Some(sky), world)?;
                    sky.check_when_ready(world)?;
                    Ok::<_, SceneError>(sky)
                })
                .transpose()?;
            if new_sky.is_some() || light_file.is_some() {
                let old_file = world
                    .get_resource::<crate::Sky>()
                    .and_then(|old| old.light_file);
                let mut sky =
                    new_sky.unwrap_or_else(|| world.resource_or_default::<crate::Sky>().clone());
                sky.light_file = light_file.unwrap_or(old_file);
                world.insert_resource(sky);
            }
            let environment = world.resource_or_default::<Environment>();
            patch.apply(environment);
            let lighting = *environment;
            Ok(SceneCommandResult::EnvironmentUpdated(Box::new(
                crate::EnvironmentUpdate {
                    lighting,
                    sky: crate::Sky::file_of(world)?,
                    sky_light_file: crate::Sky::light_file_of(world)?,
                },
            )))
        }
        SceneCommand::SetCamera2D {
            x,
            y,
            half_height,
            layers,
        } => {
            let mut cam = world
                .get_resource::<Camera2D>()
                .copied()
                .unwrap_or_default();
            if let Some(x) = x {
                cam.position.x = x;
            }
            if let Some(y) = y {
                cam.position.y = y;
            }
            if let Some(hh) = half_height {
                cam.half_height = crate::CAMERA_LIMITS.half_height(hh)?;
            }
            let names = crate::view_layer_names(world);
            if let Some(layers) = layers {
                cam.layers = names.mask(&layers)?;
            }
            let file = cam.to_file(names)?;
            world.insert_resource(cam);
            Ok(SceneCommandResult::Camera2DUpdated(file))
        }
        SceneCommand::SetCamera3D {
            position,
            target,
            fov_y_degrees,
            layers,
        } => {
            let mut cam = world
                .get_resource::<Camera3D>()
                .copied()
                .unwrap_or_default();
            if let Some(p) = position {
                cam.position = Vec3::from_array(p);
            }
            if let Some(t) = target {
                cam.target = Vec3::from_array(t);
            }
            if let Some(fov) = fov_y_degrees {
                cam.fov_y_degrees = crate::CAMERA_LIMITS.field_of_view(fov)?;
            }
            let names = crate::view_layer_names(world);
            if let Some(layers) = layers {
                cam.layers = names.mask(&layers)?;
            }
            let file = cam.to_file(names)?;
            world.insert_resource(cam);
            Ok(SceneCommandResult::Camera3DUpdated(file))
        }
    }
}

/// Checks the parent before the spawn, so that a refused command makes no entity.
fn spawn_under(world: &mut World, parent: Option<u64>) -> Result<Entity, HierarchyError> {
    let parent = parent.map(Entity::from_u64);
    if let Some(gone) = parent.filter(|&parent| !world.is_alive(parent)) {
        return Err(HierarchyError::ParentNotFound(gone.to_u64()));
    }
    let entity = world.spawn();
    set_parent(world, entity, parent, KeepTransform::Local)?;
    Ok(entity)
}

fn is_limp(strength: &f32) -> bool {
    *strength == 0.0
}
