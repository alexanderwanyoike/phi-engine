use phi_asset::{AssetError, AssetPath};

use crate::game_material_loader::material_source;
use crate::MaterialKind;

/// Reads the kind of a material file.
///
/// # Errors
/// Gives the parse error of the material loader, with the file and the JSON path. Only a valid
/// material gives a kind, so the names file and the loader agree on each material.
pub fn material_kind_of(bytes: &[u8], path: &AssetPath) -> Result<MaterialKind, AssetError> {
    Ok(material_source(bytes, path)?.kind)
}
