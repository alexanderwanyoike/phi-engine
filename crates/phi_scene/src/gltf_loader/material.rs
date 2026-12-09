use phi_core::Color;

use crate::material_3d::{check_cutoff, InvalidAlphaCutoff};
use crate::{AlphaMode, Material3D};

// glTF material defaults differ from the defaults of a built-in shape.
pub(super) fn read(material: &gltf::Material<'_>) -> Result<Material3D, InvalidAlphaCutoff> {
    let pbr = material.pbr_metallic_roughness();
    let [r, g, b, a] = pbr.base_color_factor();
    let [er, eg, eb] = material.emissive_factor();
    Ok(Material3D {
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
    })
}
