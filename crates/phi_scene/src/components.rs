use phi_core::{Color, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::{CameraClear, LayerMask, ViewLayerError, ViewLayerNames, ViewLayerSelection};

/// Analytical SDF shapes rendered cleanly at any resolution with HDR emissive bloom support.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Shape2D {
    #[default]
    Quad = 0,
    Circle = 1,
    Ring = 2,
    Diamond = 3,
    Triangle = 4,
}

impl Shape2D {
    pub fn as_u32(self) -> u32 {
        self as u32
    }
}

pub use crate::sprite::Sprite2D;

/// Built-in procedural 3D primitive mesh types for rapid prototyping & stylized 3D worlds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum MeshShape3D {
    #[default]
    Cube,
    Sphere,
    Plane,
    Cylinder,
    Pyramid,
}

pub use crate::material_3d::Material3D;

pub use crate::mesh_component::Mesh3D;

/// The shared orthographic camera fields.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "L: Serialize + Default + PartialEq",
        deserialize = "L: Deserialize<'de> + Default"
    )
)]
pub struct Camera2DData<L> {
    pub position: Vec2,
    /// Half-height of the visible world in world units.
    pub half_height: f32,
    /// The background of a frame with no 3D scene.
    pub clear: CameraClear,
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub layers: L,
}

/// Active 2D orthographic camera resource.
pub type Camera2D = Camera2DData<LayerMask>;
/// The main 2D camera in a scene file.
pub type Camera2DFile = Camera2DData<ViewLayerSelection>;

/// The background of a 2D frame when the scene gives no clear colour. It is almost black.
const DEFAULT_CLEAR_COLOR: Color = Color::rgb(0.025, 0.028, 0.055);

impl<L: Default> Default for Camera2DData<L> {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            half_height: 12.0,
            clear: CameraClear::Color(DEFAULT_CLEAR_COLOR),
            layers: L::default(),
        }
    }
}

impl<L> Camera2DData<L> {
    fn with_layers<M>(&self, layers: M) -> Camera2DData<M> {
        Camera2DData {
            position: self.position,
            half_height: self.half_height,
            clear: self.clear,
            layers,
        }
    }
}

impl Camera2DFile {
    pub(crate) fn resolve(&self, names: &ViewLayerNames) -> Result<Camera2D, ViewLayerError> {
        Ok(self.with_layers(names.mask(&self.layers)?))
    }
}

impl Camera2D {
    /// Gives the camera's file fields with project layer names.
    /// # Errors
    /// Returns an error if a layer bit has no project name.
    pub fn to_file(self, names: &ViewLayerNames) -> Result<Camera2DFile, ViewLayerError> {
        Ok(self.with_layers(names.selection(self.layers)?))
    }
}

/// The shared perspective camera fields.
/// Unknown fields are an error, so that a version 2 scene with the old sky colours here fails.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "L: Serialize + Default + PartialEq",
        deserialize = "L: Deserialize<'de> + Default"
    )
)]
pub struct Camera3DData<L> {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y_degrees: f32,
    pub near: f32,
    pub far: f32,
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub layers: L,
}

/// Active 3D perspective camera resource (used whenever 3D meshes exist in the world).
pub type Camera3D = Camera3DData<LayerMask>;
/// The main 3D camera in a scene file.
pub type Camera3DFile = Camera3DData<ViewLayerSelection>;

impl<L: Default> Default for Camera3DData<L> {
    fn default() -> Self {
        Self {
            position: Vec3::new(11.0, 7.5, 13.0),
            target: Vec3::new(0.0, 1.8, 0.0),
            up: Vec3::Y,
            fov_y_degrees: 50.0,
            near: 0.1,
            far: 200.0,
            layers: L::default(),
        }
    }
}

impl<L> Camera3DData<L> {
    fn with_layers<M>(&self, layers: M) -> Camera3DData<M> {
        Camera3DData {
            position: self.position,
            target: self.target,
            up: self.up,
            fov_y_degrees: self.fov_y_degrees,
            near: self.near,
            far: self.far,
            layers,
        }
    }
}

impl Camera3DFile {
    pub(crate) fn resolve(&self, names: &ViewLayerNames) -> Result<Camera3D, ViewLayerError> {
        Ok(self.with_layers(names.mask(&self.layers)?))
    }
}

impl Camera3D {
    /// Gives the camera's file fields with project layer names.
    /// # Errors
    /// Returns an error if a layer bit has no project name.
    pub fn to_file(self, names: &ViewLayerNames) -> Result<Camera3DFile, ViewLayerError> {
        Ok(self.with_layers(names.selection(self.layers)?))
    }
}

/// The sun of a 3D scene. The ambient light is in `Environment`. Unknown fields are an error,
/// so that a version 2 scene with the old ambient light here fails.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "L: Serialize + Default + PartialEq",
        deserialize = "L: Deserialize<'de> + Default"
    )
)]
pub struct DirectionalLightData<L> {
    pub direction: Vec3,
    pub color: Color,
    pub intensity: f32,
    #[serde(default)]
    pub shadows: bool,
    #[serde(default = "sun_depth_bias")]
    pub shadow_depth_bias: f32,
    #[serde(default = "sun_normal_bias")]
    pub shadow_normal_bias: f32,
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub shadow_caster_layers: L,
}

/// The sun resource of a 3D scene.
pub type DirectionalLight = DirectionalLightData<LayerMask>;
/// The sun in a scene file.
pub type DirectionalLightFile = DirectionalLightData<ViewLayerSelection>;

// Default directional shadow biases from Bevy 0.18.1 (MIT or Apache-2.0).
const fn sun_depth_bias() -> f32 {
    0.02
}

const fn sun_normal_bias() -> f32 {
    1.8
}

impl<L: Default> Default for DirectionalLightData<L> {
    fn default() -> Self {
        Self {
            direction: Vec3::new(-0.55, -0.80, -0.45),
            color: Color::rgb(1.0, 0.92, 0.82),
            intensity: 2.8,
            shadows: false,
            shadow_depth_bias: sun_depth_bias(),
            shadow_normal_bias: sun_normal_bias(),
            shadow_caster_layers: L::default(),
        }
    }
}

impl<L> DirectionalLightData<L> {
    fn with_layers<M>(&self, shadow_caster_layers: M) -> DirectionalLightData<M> {
        DirectionalLightData {
            direction: self.direction,
            color: self.color,
            intensity: self.intensity,
            shadows: self.shadows,
            shadow_depth_bias: self.shadow_depth_bias,
            shadow_normal_bias: self.shadow_normal_bias,
            shadow_caster_layers,
        }
    }
}

impl DirectionalLightFile {
    pub(crate) fn resolve(
        &self,
        names: &ViewLayerNames,
    ) -> Result<DirectionalLight, ViewLayerError> {
        Ok(self.with_layers(names.mask(&self.shadow_caster_layers)?))
    }
}

impl DirectionalLight {
    /// Gives the sun's file fields with project layer names.
    /// # Errors
    /// Returns an error if a layer bit has no project name.
    pub fn to_file(self, names: &ViewLayerNames) -> Result<DirectionalLightFile, ViewLayerError> {
        Ok(self.with_layers(names.selection(self.shadow_caster_layers)?))
    }
}

/// Dynamic 3D point light (attach alongside `Transform3D`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "L: Serialize + Default + PartialEq",
        deserialize = "L: Deserialize<'de> + Default"
    )
)]
pub struct PointLightData<L> {
    pub color: Color,
    pub intensity: f32,
    pub radius: f32,
    #[serde(default)]
    pub shadows: bool,
    #[serde(default = "point_depth_bias")]
    pub shadow_depth_bias: f32,
    #[serde(default = "point_normal_bias")]
    pub shadow_normal_bias: f32,
    #[serde(
        default,
        skip_serializing_if = "crate::view_layer_selection::is_default"
    )]
    pub shadow_caster_layers: L,
}

/// The point light component.
pub type PointLight = PointLightData<LayerMask>;
/// A point light in a scene or prefab file.
pub type PointLightFile = PointLightData<ViewLayerSelection>;

impl<L: Default> PointLightData<L> {
    pub fn new(color: Color, intensity: f32, radius: f32) -> Self {
        Self {
            color,
            intensity,
            radius: radius.max(0.5),
            shadows: false,
            shadow_depth_bias: point_depth_bias(),
            shadow_normal_bias: point_normal_bias(),
            shadow_caster_layers: L::default(),
        }
    }
}

impl<L> PointLightData<L> {
    fn with_layers<M>(&self, shadow_caster_layers: M) -> PointLightData<M> {
        PointLightData {
            color: self.color,
            intensity: self.intensity,
            radius: self.radius,
            shadows: self.shadows,
            shadow_depth_bias: self.shadow_depth_bias,
            shadow_normal_bias: self.shadow_normal_bias,
            shadow_caster_layers,
        }
    }
}

impl PointLightFile {
    pub(crate) fn resolve(&self, names: &ViewLayerNames) -> Result<PointLight, ViewLayerError> {
        Ok(self.with_layers(names.mask(&self.shadow_caster_layers)?))
    }
}

impl PointLight {
    /// Gives the light's file fields with project layer names.
    /// # Errors
    /// Returns an error if a layer bit has no project name.
    pub fn to_file(self, names: &ViewLayerNames) -> Result<PointLightFile, ViewLayerError> {
        Ok(self.with_layers(names.selection(self.shadow_caster_layers)?))
    }
}

// Bevy 0.18.1 point light defaults (MIT or Apache-2.0).
const fn point_depth_bias() -> f32 {
    0.08
}

const fn point_normal_bias() -> f32 {
    0.6
}

/// Live-tunable HDR bloom and UE4-inspired color grading settings shared by 2D and 3D passes.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PostProcessSettings {
    pub tonemap: crate::Tonemap,
    pub bloom_enabled: bool,
    pub bloom_threshold: f32,
    pub bloom_intensity: f32,
    pub bloom_knee: f32,
    pub exposure: f32,
    pub saturation: f32,
    pub vibrance: f32,
    pub contrast: f32,
    #[serde(deserialize_with = "deserialize_vignette")]
    pub vignette: f32,
}

impl Default for PostProcessSettings {
    fn default() -> Self {
        Self {
            tonemap: crate::Tonemap::default(),
            bloom_enabled: true,
            bloom_threshold: 0.85,
            bloom_intensity: 0.55,
            bloom_knee: 0.35,
            exposure: 1.12,
            saturation: 1.28,
            vibrance: 0.22,
            contrast: 1.06,
            vignette: 0.14,
        }
    }
}

fn deserialize_vignette<'de, D: serde::Deserializer<'de>>(input: D) -> Result<f32, D::Error> {
    let value = f64::deserialize(input)?;
    crate::command::validate_vignette(value).map_err(serde::de::Error::custom)
}

/// Declarative script component attachment stored on an entity (analogous to a Unity
/// `MonoBehaviour` or Godot attached script with exported inspector properties).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptAttachment {
    pub component: String,
    #[serde(default)]
    pub props: serde_json::Map<String, serde_json::Value>,
}

/// Component holding all TypeScript behavior scripts attached to an entity.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScriptComponents(pub Vec<ScriptAttachment>);
