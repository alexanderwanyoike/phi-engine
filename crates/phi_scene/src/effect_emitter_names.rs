use phi_asset::{AssetError, AssetPath};

use crate::effect_loader::read_effect;

/// Lists the emitter names of an effect file in file order.
///
/// # Errors
/// Gives the parse error of the effect loader, with the file and the JSON path. Only a valid
/// effect gives names, because a script can use an emitter only when its effect loads.
pub fn effect_emitter_names(bytes: &[u8], path: &AssetPath) -> Result<Vec<String>, AssetError> {
    Ok(read_effect(bytes, path)?
        .emitters()
        .iter()
        .map(|emitter| emitter.name.clone())
        .collect())
}
