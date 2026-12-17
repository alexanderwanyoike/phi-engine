use glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use serde::{Deserialize, Deserializer, Serialize};

/// Linear RGBA color. Channel values > 1.0 are valid HDR colors for bloom emission.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    pub const WHITE: Self = Self::rgb(1.0, 1.0, 1.0);
    pub const BLACK: Self = Self::rgb(0.0, 0.0, 0.0);
    pub const DEEP_VOID: Self = Self::rgb(0.025, 0.028, 0.055);
    pub const NEON_CYAN: Self = Self::rgb(0.08, 0.92, 1.0);
    pub const NEON_MAGENTA: Self = Self::rgb(1.0, 0.12, 0.68);
    pub const NEON_ORANGE: Self = Self::rgb(1.0, 0.42, 0.06);
    pub const NEON_LIME: Self = Self::rgb(0.28, 1.0, 0.22);
    pub const NEON_GOLD: Self = Self::rgb(1.0, 0.82, 0.12);
    pub const SLATE_METAL: Self = Self::rgb(0.18, 0.22, 0.32);

    pub const fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Converts sRGB channels to linear values and keeps alpha.
    pub fn from_srgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self::rgba(srgb_to_linear(r), srgb_to_linear(g), srgb_to_linear(b), a)
    }

    pub fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    pub fn to_rgb_array(self) -> [f32; 3] {
        [self.r, self.g, self.b]
    }

    pub fn scaled_hdr(self, emissive: f32) -> [f32; 4] {
        let boost = emissive.max(0.0);
        [self.r * boost, self.g * boost, self.b * boost, self.a]
    }
}

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

impl Default for Color {
    fn default() -> Self {
        Self::WHITE
    }
}

/// Human-readable entity name (used in Visual Editor, RPC, and MCP queries).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Name(pub String);

/// Lightweight semantic tag (e.g., `"player"`, `"enemy"`, `"bullet"`, `"pickup"`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag(pub String);

/// 2D spatial transform with `z` ordering layer.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform2D {
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
    pub z: f32,
}

impl Default for Transform2D {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            rotation: 0.0,
            scale: Vec2::ONE,
            z: 0.0,
        }
    }
}

impl Transform2D {
    pub fn from_xy(x: f32, y: f32) -> Self {
        Self {
            position: Vec2::new(x, y),
            ..Default::default()
        }
    }

    pub fn with_scale(mut self, sx: f32, sy: f32) -> Self {
        self.scale = Vec2::new(sx, sy);
        self
    }

    pub fn with_rotation(mut self, radians: f32) -> Self {
        self.rotation = radians;
        self
    }

    pub fn with_z(mut self, z: f32) -> Self {
        self.z = z;
        self
    }
}

/// 3D spatial transform used by the 3D PBR renderer and physics plugins.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transform3D {
    pub position: Vec3,
    #[serde(deserialize_with = "deserialize_rotation")]
    pub rotation: Quat,
    pub scale: Vec3,
}

/// Gives a unit rotation for finite, nonzero quaternion coordinates.
pub fn normalized_rotation(rotation: Quat) -> Option<Quat> {
    let numbers = Vec4::from_array(rotation.to_array());
    if !numbers.is_finite() {
        return None;
    }
    let largest = numbers.abs().max_element();
    if largest == 0.0 {
        return None;
    }
    // Dividing before squaring keeps the length of a finite quaternion in range.
    (numbers / Vec4::splat(largest))
        .try_normalize()
        .map(Quat::from_vec4)
}

fn deserialize_rotation<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Quat, D::Error> {
    let rotation = Quat::deserialize(deserializer)?;
    if rotation.is_normalized() {
        return Ok(rotation);
    }
    normalized_rotation(rotation)
        .ok_or_else(|| serde::de::Error::custom("a 3D rotation must be finite and not zero"))
}

impl Default for Transform3D {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

impl Transform3D {
    pub fn from_xyz(x: f32, y: f32, z: f32) -> Self {
        Self {
            position: Vec3::new(x, y, z),
            ..Default::default()
        }
    }

    pub fn with_scale(mut self, scale: Vec3) -> Self {
        self.scale = scale;
        self
    }

    pub fn with_uniform_scale(mut self, s: f32) -> Self {
        self.scale = Vec3::splat(s);
        self
    }

    pub fn with_rotation(mut self, rotation: Quat) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

/// Why the game is paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PauseReason {
    /// A script paused the game.
    Game,
    /// The window lost the focus, or the player cannot see it.
    Focus,
    /// A held asset load must finish before the next fixed step.
    Loading,
}

/// Frame timing resource automatically updated by `App::tick`.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Time {
    pub delta: f32,
    pub elapsed: f64,
    pub frame: u64,
    pub fixed_dt: f32,
    pub accumulator: f32,
    /// `Some` while the game is paused.
    pub paused: Option<PauseReason>,
    /// A loading pause to restore when another pause owner resumes.
    #[serde(default)]
    pub loading_held: bool,
}

impl Time {
    /// Updates the loading owner without taking the active game or focus pause.
    pub fn set_loading(&mut self, held: bool) {
        self.loading_held = held;
        match (held, self.paused) {
            (true, None) => self.paused = Some(PauseReason::Loading),
            (false, Some(PauseReason::Loading)) => self.paused = None,
            _ => {}
        }
    }

    /// A resume can clear a game or focus pause, but not a loading owner.
    pub fn resume(&mut self) {
        if self.paused != Some(PauseReason::Loading) {
            self.paused = self.loading_held.then_some(PauseReason::Loading);
        }
    }
}

impl Default for Time {
    fn default() -> Self {
        Self {
            delta: 1.0 / 60.0,
            elapsed: 0.0,
            frame: 0,
            fixed_dt: 1.0 / 60.0,
            accumulator: 0.0,
            paused: None,
            loading_held: false,
        }
    }
}

impl Time {
    /// Divides the time left by the duration of one fixed step.
    ///
    /// A frame that reaches the fixed step limit keeps only a fraction of a step.
    /// If a pause leaves one full step or more, the result is 1.
    pub fn fixed_fraction(&self) -> f32 {
        (self.accumulator / self.fixed_dt).min(1.0)
    }
}
