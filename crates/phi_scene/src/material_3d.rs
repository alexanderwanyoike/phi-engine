use std::convert::{identity, Infallible};

use phi_asset::Handle;
use phi_core::Color;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{GameMaterial, MaterialParams, MeshMaterialChoice, TextureFileLink, TextureLink};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AlphaMode {
    #[default]
    Opaque,
    Mask,
    Blend,
}

/// The coordinates for both material maps.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextureMapping {
    #[default]
    Mesh,
    Screen,
}

impl TextureMapping {
    fn is_mesh(&self) -> bool {
        *self == Self::Mesh
    }
}

/// PBR material of a 3D mesh.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(
    deny_unknown_fields,
    bound(
        serialize = "C: Serialize, T: Serialize, F: Serialize, P: Serialize",
        deserialize = "C: Deserialize<'de>, T: Deserialize<'de>, F: Deserialize<'de>, P: Deserialize<'de>"
    )
)]
pub struct Material<C, T, F = (), P = NoMaterialParams> {
    pub albedo: C,
    pub metallic: f32,
    pub roughness: f32,
    pub emissive: C,
    pub emissive_strength: f32,
    #[serde(default)]
    pub alpha_mode: AlphaMode,
    #[serde(default = "default_cutoff", deserialize_with = "deserialize_cutoff")]
    pub alpha_cutoff: f32,
    #[serde(default)]
    pub double_sided: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_color_texture: Option<T>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub emissive_texture: Option<T>,
    /// Linear data with the metal in blue and the roughness in green, as glTF gives them. Each
    /// value multiplies its factor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metallic_roughness_texture: Option<T>,
    /// Linear data with the occlusion in red, as glTF gives it. It darkens only indirect light.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub occlusion_texture: Option<T>,
    /// How much the occlusion map darkens, from 0 (none) to 1 (all of the map).
    #[serde(
        default = "full_map_effect",
        deserialize_with = "deserialize_occlusion_strength",
        skip_serializing_if = "is_full_map_effect"
    )]
    pub occlusion_strength: f32,
    /// Linear tangent space normals as glTF gives them, with green up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub normal_texture: Option<T>,
    /// Multiplies x and y of each map normal. A negative value turns the bumps inside out.
    #[serde(
        default = "full_map_effect",
        deserialize_with = "deserialize_normal_scale",
        skip_serializing_if = "is_full_map_effect"
    )]
    pub normal_scale: f32,
    #[serde(default, skip_serializing_if = "TextureMapping::is_mesh")]
    pub texture_mapping: TextureMapping,
    /// Shows the base colour plus the emissive colour, then fog. It receives no light or shadow.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unlit: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<F>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<P>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NoMaterialParams {}

const fn default_cutoff() -> f32 {
    0.5
}

/// The default occlusion strength and normal scale, which give each map its full effect.
const fn full_map_effect() -> f32 {
    1.0
}

fn is_full_map_effect(value: &f32) -> bool {
    *value == full_map_effect()
}

#[derive(Debug, thiserror::Error)]
#[error("alpha cutoff must be a finite number at or above 0, such as 0.5. It is {0}")]
pub(crate) struct InvalidAlphaCutoff(f32);

pub(crate) fn check_cutoff(value: f32) -> Result<f32, InvalidAlphaCutoff> {
    if value.is_finite() && value >= 0.0 {
        Ok(value)
    } else {
        Err(InvalidAlphaCutoff(value))
    }
}

fn deserialize_cutoff<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    check_cutoff(f32::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

#[derive(Debug, thiserror::Error)]
#[error("needs a number from 0 to 1, such as 1. It is {0}")]
pub(crate) struct InvalidOcclusionStrength(f32);

pub(crate) fn check_occlusion_strength(value: f32) -> Result<f32, InvalidOcclusionStrength> {
    if (0.0..=1.0).contains(&value) {
        Ok(value)
    } else {
        Err(InvalidOcclusionStrength(value))
    }
}

fn deserialize_occlusion_strength<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<f32, D::Error> {
    check_occlusion_strength(f32::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

#[derive(Debug, thiserror::Error)]
#[error("needs a finite number, such as 1. It is {0}")]
pub(crate) struct InvalidNormalScale(f32);

pub(crate) fn check_normal_scale(value: f32) -> Result<f32, InvalidNormalScale> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(InvalidNormalScale(value))
    }
}

fn deserialize_normal_scale<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f32, D::Error> {
    check_normal_scale(f32::deserialize(deserializer)?).map_err(serde::de::Error::custom)
}

/// A live material with typed texture links.
pub type Material3D<C = Color> = Material<C, TextureLink, Handle<GameMaterial>>;
/// A scene or prefab material with project paths or render texture names for its maps.
pub type MaterialFile =
    Material<Color, TextureFileLink, MeshMaterialChoice, MaterialParams<TextureFileLink>>;

impl<C, T, F, P> Material<C, T, F, P> {
    /// Each present map with its file field name.
    pub fn texture_links(&self) -> impl Iterator<Item = (&'static str, &T)> {
        [
            ("base_color_texture", self.base_color_texture.as_ref()),
            ("emissive_texture", self.emissive_texture.as_ref()),
            (
                "metallic_roughness_texture",
                self.metallic_roughness_texture.as_ref(),
            ),
            ("occlusion_texture", self.occlusion_texture.as_ref()),
            ("normal_texture", self.normal_texture.as_ref()),
        ]
        .into_iter()
        .filter_map(|(field, link)| link.map(|link| (field, link)))
    }

    /// Converts the colour factors and keeps the other material values.
    pub fn map_color<U>(self, convert: impl FnMut(C) -> U) -> Material<U, T, F, P> {
        self.try_map(convert, Ok::<_, Infallible>, Ok, identity)
            .unwrap_or_else(|never| match never {})
    }

    /// Converts each present texture link and keeps the factor values.
    ///
    /// # Errors
    /// Returns the first error from the conversion function.
    pub fn try_map_textures<U, E>(
        self,
        mut convert: impl FnMut(T) -> Result<U, E>,
    ) -> Result<Material<C, U, F, P>, E> {
        self.try_map(
            identity,
            |link| link.map(&mut convert).transpose(),
            Ok,
            identity,
        )
    }

    /// Removes the texture links and screen mapping.
    pub fn without_textures<U>(self) -> Material<C, U, F, P> {
        let factors = Self {
            texture_mapping: TextureMapping::Mesh,
            ..self
        };
        factors
            .try_map(identity, |_| Ok::<_, Infallible>(None), Ok, identity)
            .unwrap_or_else(|never| match never {})
    }

    /// Converts the material file link and keeps the factor and texture values.
    pub fn try_map_file<U, E>(
        self,
        convert: impl FnOnce(F) -> Result<U, E>,
    ) -> Result<Material<C, T, U, P>, E> {
        self.try_map(identity, Ok, |file| file.map(convert).transpose(), identity)
    }

    /// Sets the material file link, which may have a different type.
    pub fn with_file<U>(self, file: Option<U>) -> Material<C, T, U, P> {
        self.try_map(identity, Ok::<_, Infallible>, |_| Ok(file), identity)
            .unwrap_or_else(|never| match never {})
    }

    pub fn with_params<U>(self, params: Option<U>) -> Material<C, T, F, U> {
        self.try_map(identity, Ok::<_, Infallible>, Ok, |_| params)
            .unwrap_or_else(|never| match never {})
    }

    fn try_map<U, V, W, Q, E>(
        self,
        mut color: impl FnMut(C) -> U,
        mut texture: impl FnMut(Option<T>) -> Result<Option<V>, E>,
        file: impl FnOnce(Option<F>) -> Result<Option<W>, E>,
        params: impl FnOnce(Option<P>) -> Option<Q>,
    ) -> Result<Material<U, V, W, Q>, E> {
        Ok(Material {
            albedo: color(self.albedo),
            metallic: self.metallic,
            roughness: self.roughness,
            emissive: color(self.emissive),
            emissive_strength: self.emissive_strength,
            alpha_mode: self.alpha_mode,
            alpha_cutoff: self.alpha_cutoff,
            double_sided: self.double_sided,
            base_color_texture: texture(self.base_color_texture)?,
            emissive_texture: texture(self.emissive_texture)?,
            metallic_roughness_texture: texture(self.metallic_roughness_texture)?,
            occlusion_texture: texture(self.occlusion_texture)?,
            occlusion_strength: self.occlusion_strength,
            normal_texture: texture(self.normal_texture)?,
            normal_scale: self.normal_scale,
            texture_mapping: self.texture_mapping,
            unlit: self.unlit,
            file: file(self.file)?,
            params: params(self.params),
        })
    }
}

impl<T, F, P> Default for Material<Color, T, F, P> {
    fn default() -> Self {
        Self {
            albedo: Color::WHITE,
            metallic: 0.15,
            roughness: 0.45,
            emissive: Color::BLACK,
            emissive_strength: 0.0,
            alpha_mode: AlphaMode::Opaque,
            alpha_cutoff: default_cutoff(),
            double_sided: false,
            base_color_texture: None,
            emissive_texture: None,
            metallic_roughness_texture: None,
            occlusion_texture: None,
            occlusion_strength: full_map_effect(),
            normal_texture: None,
            normal_scale: full_map_effect(),
            texture_mapping: TextureMapping::Mesh,
            unlit: false,
            file: None,
            params: None,
        }
    }
}

impl Material3D {
    /// The render textures sampled by the maps.
    pub fn render_texture_links(&self) -> impl Iterator<Item = crate::RenderTextureId> + '_ {
        self.texture_links().filter_map(|(_, link)| match *link {
            TextureLink::Image(_) => None,
            TextureLink::Render(id) => Some(id),
        })
    }

    /// The implicit material of a glTF primitive with no material index.
    pub fn gltf_default() -> Self {
        Self {
            metallic: 1.0,
            roughness: 1.0,
            emissive_strength: 1.0,
            ..Self::default()
        }
    }

    pub fn pbr(albedo: Color, metallic: f32, roughness: f32) -> Self {
        Self {
            albedo,
            metallic: metallic.clamp(0.0, 1.0),
            roughness: roughness.clamp(0.06, 1.0),
            ..Self::default()
        }
    }

    pub fn emissive(color: Color, strength: f32) -> Self {
        Self {
            albedo: color,
            metallic: 0.1,
            roughness: 0.25,
            emissive: color,
            emissive_strength: strength.max(0.0),
            ..Self::default()
        }
    }

    pub fn is_masked_out(&self) -> bool {
        self.alpha_mode == AlphaMode::Mask && self.albedo.a < self.alpha_cutoff
    }
}
