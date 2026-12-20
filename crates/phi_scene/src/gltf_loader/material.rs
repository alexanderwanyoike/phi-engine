use phi_asset::{AssetPath, AssetPathError};
use phi_core::Color;

use crate::material_3d::{
    check_cutoff, check_normal_scale, check_occlusion_strength, InvalidAlphaCutoff,
    InvalidNormalScale, InvalidOcclusionStrength,
};
use crate::{AlphaMode, MaterialFile, TextureFileLink, TextureMapping, TexturePath};

#[derive(Debug, thiserror::Error)]
pub(super) enum MaterialError {
    #[error(transparent)]
    AlphaCutoff(#[from] InvalidAlphaCutoff),
    #[error("occlusionTexture.strength: {0}")]
    OcclusionStrength(#[from] InvalidOcclusionStrength),
    #[error("normalTexture.scale: {0}")]
    NormalScale(#[from] InvalidNormalScale),
    #[error(transparent)]
    TexturePath(#[from] AssetPathError),
}

// glTF material defaults differ from the defaults of a built-in shape.
pub(super) fn read(
    material: &gltf::Material<'_>,
    path: &AssetPath,
) -> Result<MaterialFile, MaterialError> {
    let pbr = material.pbr_metallic_roughness();
    let [r, g, b, a] = pbr.base_color_factor();
    let [er, eg, eb] = material.emissive_factor();
    let occlusion = material
        .occlusion_texture()
        .filter(|occlusion| occlusion.tex_coord() == 0);
    let normal = material
        .normal_texture()
        .filter(|normal| normal.tex_coord() == 0);
    Ok(MaterialFile {
        albedo: Color::rgba(r, g, b, a),
        metallic: pbr.metallic_factor(),
        roughness: pbr.roughness_factor(),
        emissive: Color::rgb(er, eg, eb),
        emissive_strength: material.emissive_strength().unwrap_or(1.0),
        alpha_mode: match material.alpha_mode() {
            gltf::material::AlphaMode::Opaque => AlphaMode::Opaque,
            gltf::material::AlphaMode::Mask => AlphaMode::Mask,
            gltf::material::AlphaMode::Blend => AlphaMode::Blend,
        },
        alpha_cutoff: check_cutoff(material.alpha_cutoff().unwrap_or(0.5))?,
        double_sided: material.double_sided(),
        base_color_texture: texture_path(
            path,
            pbr.base_color_texture().and_then(uv_set_0_texture),
        )?,
        emissive_texture: texture_path(
            path,
            material.emissive_texture().and_then(uv_set_0_texture),
        )?,
        metallic_roughness_texture: texture_path(
            path,
            pbr.metallic_roughness_texture().and_then(uv_set_0_texture),
        )?,
        occlusion_texture: texture_path(
            path,
            occlusion
                .as_ref()
                .map(gltf::material::OcclusionTexture::texture),
        )?,
        occlusion_strength: occlusion.map_or(Ok(1.0), |occlusion| {
            check_occlusion_strength(occlusion.strength())
        })?,
        normal_texture: texture_path(
            path,
            normal.as_ref().map(gltf::material::NormalTexture::texture),
        )?,
        normal_scale: normal.map_or(Ok(1.0), |normal| check_normal_scale(normal.scale()))?,
        texture_mapping: TextureMapping::Mesh,
        unlit: material.unlit(),
        file: None,
        params: None,
    })
}

/// The texture of a map on UV set 0. A map on another set gives no link.
fn uv_set_0_texture(info: gltf::texture::Info<'_>) -> Option<gltf::Texture<'_>> {
    (info.tex_coord() == 0).then(|| info.texture())
}

/// The labelled path of the image of a map.
fn texture_path(
    path: &AssetPath,
    texture: Option<gltf::Texture<'_>>,
) -> Result<Option<TextureFileLink>, AssetPathError> {
    texture
        .map(|texture| {
            let labelled = path.with_label(&format!("Texture{}", texture.index()))?;
            TexturePath::new(&labelled.to_string()).map(TextureFileLink::from)
        })
        .transpose()
}

pub(super) fn texture_coordinate_warnings(
    index: usize,
    material: &gltf::Material<'_>,
) -> Vec<String> {
    let pbr = material.pbr_metallic_roughness();
    [
        (
            "base colour texture",
            pbr.base_color_texture().map(|info| info.tex_coord()),
        ),
        (
            "emissive texture",
            material.emissive_texture().map(|info| info.tex_coord()),
        ),
        (
            "metallic and roughness texture",
            pbr.metallic_roughness_texture()
                .map(|info| info.tex_coord()),
        ),
        (
            "occlusion texture",
            material
                .occlusion_texture()
                .map(|occlusion| occlusion.tex_coord()),
        ),
        (
            "normal texture",
            material.normal_texture().map(|normal| normal.tex_coord()),
        ),
    ]
    .into_iter()
    .filter_map(move |(field, set)| {
        let set = set?;
        (set != 0).then(|| {
            format!(
                "Material{index} {field} uses texture coordinates {set}; only set 0 is supported."
            )
        })
    })
    .collect()
}
