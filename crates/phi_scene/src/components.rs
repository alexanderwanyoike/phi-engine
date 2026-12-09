use phi_core::{Color, Vec2, Vec3};
use serde::{Deserialize, Serialize};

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

/// 2D visual sprite component. `emissive > 1.0` pushes color into HDR so it triggers bloom glow.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Sprite2D {
    pub color: Color,
    pub emissive: f32,
    pub shape: Shape2D,
    pub visible: bool,
}

impl Default for Sprite2D {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            emissive: 1.0,
            shape: Shape2D::Quad,
            visible: true,
        }
    }
}

impl Sprite2D {
    pub fn neon(color: Color, emissive: f32, shape: Shape2D) -> Self {
        Self {
            color,
            emissive,
            shape,
            visible: true,
        }
    }
}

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

/// PBR material component for 3D meshes. Emissive colors > 1.0 trigger the shared HDR bloom pass.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Material3D {
    pub albedo: Color,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: Color,
    pub emissive_strength: f32,
}

impl Default for Material3D {
    fn default() -> Self {
        Self {
            albedo: Color::WHITE,
            metallic: 0.15,
            roughness: 0.45,
            emissive: Color::BLACK,
            emissive_strength: 0.0,
        }
    }
}

impl Material3D {
    pub fn pbr(albedo: Color, metallic: f32, roughness: f32) -> Self {
        Self {
            albedo,
            metallic: metallic.clamp(0.0, 1.0),
            roughness: roughness.clamp(0.06, 1.0),
            emissive: Color::BLACK,
            emissive_strength: 0.0,
        }
    }

    pub fn emissive(color: Color, strength: f32) -> Self {
        Self {
            albedo: color,
            metallic: 0.1,
            roughness: 0.25,
            emissive: color,
            emissive_strength: strength.max(0.0),
        }
    }
}

/// 3D renderable mesh component combining primitive geometry and a PBR material.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Mesh3D {
    pub shape: MeshShape3D,
    pub material: Material3D,
    pub visible: bool,
}

impl Mesh3D {
    pub fn new(shape: MeshShape3D, material: Material3D) -> Self {
        Self {
            shape,
            material,
            visible: true,
        }
    }
}

/// Active 2D orthographic camera resource.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Camera2D {
    pub position: Vec2,
    /// Half-height of the visible world in world units.
    pub half_height: f32,
    pub clear_color: Color,
}

impl Default for Camera2D {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            half_height: 12.0,
            clear_color: Color::DEEP_VOID,
        }
    }
}

/// Active 3D perspective camera resource (used whenever 3D meshes exist in the world).
/// Unknown fields are an error, so that a version 2 scene with the old sky colours here fails.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Camera3D {
    pub position: Vec3,
    pub target: Vec3,
    pub up: Vec3,
    pub fov_y_degrees: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Camera3D {
    fn default() -> Self {
        Self {
            position: Vec3::new(11.0, 7.5, 13.0),
            target: Vec3::new(0.0, 1.8, 0.0),
            up: Vec3::Y,
            fov_y_degrees: 50.0,
            near: 0.1,
            far: 200.0,
        }
    }
}

/// The sun of a 3D scene. The ambient light is in `Environment`. Unknown fields are an error,
/// so that a version 2 scene with the old ambient light here fails.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectionalLight {
    pub direction: Vec3,
    pub color: Color,
    pub intensity: f32,
    #[serde(default)]
    pub shadows: bool,
    #[serde(default = "sun_depth_bias")]
    pub shadow_depth_bias: f32,
    #[serde(default = "sun_normal_bias")]
    pub shadow_normal_bias: f32,
}

// Default directional shadow biases from Bevy 0.18.1 (MIT or Apache-2.0).
const fn sun_depth_bias() -> f32 {
    0.02
}

const fn sun_normal_bias() -> f32 {
    1.8
}

impl Default for DirectionalLight {
    fn default() -> Self {
        Self {
            direction: Vec3::new(-0.55, -0.80, -0.45),
            color: Color::rgb(1.0, 0.92, 0.82),
            intensity: 2.8,
            shadows: false,
            shadow_depth_bias: sun_depth_bias(),
            shadow_normal_bias: sun_normal_bias(),
        }
    }
}

/// Dynamic 3D point light component (attach alongside `Transform3D`).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PointLight {
    pub color: Color,
    pub intensity: f32,
    pub radius: f32,
    #[serde(default)]
    pub shadows: bool,
    #[serde(default = "point_depth_bias")]
    pub shadow_depth_bias: f32,
    #[serde(default = "point_normal_bias")]
    pub shadow_normal_bias: f32,
}

impl PointLight {
    pub fn new(color: Color, intensity: f32, radius: f32) -> Self {
        Self {
            color,
            intensity,
            radius: radius.max(0.5),
            shadows: false,
            shadow_depth_bias: point_depth_bias(),
            shadow_normal_bias: point_normal_bias(),
        }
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
#[serde(default)]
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
pub struct ScriptAttachment {
    pub component: String,
    #[serde(default)]
    pub props: serde_json::Map<String, serde_json::Value>,
}

/// Component holding all TypeScript behavior scripts attached to an entity.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ScriptComponents(pub Vec<ScriptAttachment>);
