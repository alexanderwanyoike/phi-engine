use phi_asset::{AssetPath, AssetPathError};
use phi_core::Color;

use crate::material_3d::{check_cutoff, InvalidAlphaCutoff};
use crate::{AlphaMode, MaterialFile, TextureFileLink, TextureMapping, TexturePath};

#[derive(Debug, thiserror::Error)]
pub(super) enum MaterialError {
    #[error(transparent)]
    AlphaCutoff(#[from] InvalidAlphaCutoff),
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
        base_color_texture: texture_path(path, pbr.base_color_texture())?,
        emissive_texture: texture_path(path, material.emissive_texture())?,
        metallic_roughness_texture: None,
        occlusion_texture: None,
        occlusion_strength: 1.0,
        texture_mapping: TextureMapping::Mesh,
        unlit: material.unlit(),
        file: None,
        params: None,
    })
}

fn texture_path(
    path: &AssetPath,
    info: Option<gltf::texture::Info<'_>>,
) -> Result<Option<TextureFileLink>, AssetPathError> {
    info.filter(|info| info.tex_coord() == 0)
        .map(|info| {
            let labelled = path.with_label(&format!("Texture{}", info.texture().index()))?;
            TexturePath::new(&labelled.to_string()).map(TextureFileLink::from)
        })
        .transpose()
}

pub(super) fn texture_coordinate_warnings(
    index: usize,
    material: &gltf::Material<'_>,
) -> Vec<String> {
    [
        (
            "base colour texture",
            material.pbr_metallic_roughness().base_color_texture(),
        ),
        ("emissive texture", material.emissive_texture()),
    ]
    .into_iter()
    .filter_map(move |(field, info)| {
        let set = info?.tex_coord();
        (set != 0).then(|| {
            format!(
                "Material{index} {field} uses texture coordinates {set}; only set 0 is supported."
            )
        })
    })
    .collect()
}
