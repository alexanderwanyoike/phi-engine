use std::collections::BTreeMap;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum GltfClipNamesError {
    #[error("invalid GLB header length")]
    HeaderLength,
    #[error(transparent)]
    Container(#[from] gltf::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("Node{0} is missing, has more than one parent or is in a cycle")]
    NodeTree(usize),
}

/// Lists the clip names in file order without decoding any buffer data.
///
/// # Errors
/// Returns an error for invalid GLB framing or glTF JSON.
pub fn gltf_clip_names(bytes: &[u8]) -> Result<Vec<String>, GltfClipNamesError> {
    let root = read_root(bytes)?;
    Ok(root
        .animations
        .iter()
        .enumerate()
        .map(|(index, animation)| animation_name(index, animation.name.as_deref()))
        .collect())
}

/// Reads the glTF JSON of a GLB or glTF file without decoding any buffer data.
pub(crate) fn read_root(bytes: &[u8]) -> Result<gltf::json::Root, GltfClipNamesError> {
    let container;
    let json = if bytes.starts_with(b"glTF") {
        check_glb_header(bytes)?;
        // Borrow the JSON chunk without making the Gltf parser own the whole BIN chunk.
        container = gltf::binary::Glb::from_slice(bytes)?;
        container.json.as_ref()
    } else {
        bytes
    };
    Ok(serde_json::from_slice(json)?)
}

pub(crate) fn check_glb_header(bytes: &[u8]) -> Result<(), GltfClipNamesError> {
    if !bytes.starts_with(b"glTF") {
        return Ok(());
    }
    let length = bytes
        .get(8..12)
        .and_then(|value| <[u8; 4]>::try_from(value).ok())
        .map(u32::from_le_bytes)
        .ok_or(GltfClipNamesError::HeaderLength)?;
    // gltf 1.4 subtracts the header size from this value before checking it.
    if length < 12 {
        return Err(GltfClipNamesError::HeaderLength);
    }
    Ok(())
}

pub(crate) fn animation_name(index: usize, name: Option<&str>) -> String {
    name.map(str::to_owned)
        .unwrap_or_else(|| format!("Animation{index}"))
}

pub(crate) fn duplicate_name_warnings(file: &gltf::Gltf) -> Vec<String> {
    let mut first_by_name = BTreeMap::new();
    let mut warnings = Vec::new();
    for clip in file.animations() {
        let index = clip.index();
        let name = animation_name(index, clip.name());
        match first_by_name.entry(name.clone()) {
            std::collections::btree_map::Entry::Occupied(first) => {
                warnings.push(format!(
                    "Animation{} and Animation{index} have the same clip name {name}.",
                    first.get()
                ));
            }
            std::collections::btree_map::Entry::Vacant(first) => {
                first.insert(index);
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incomplete_glb_headers_give_an_error() {
        let short = b"glTF";
        let zero_length = b"glTF\x02\x00\x00\x00\x00\x00\x00\x00";
        for bytes in [short.as_slice(), zero_length.as_slice()] {
            assert!(matches!(
                gltf_clip_names(bytes),
                Err(GltfClipNamesError::HeaderLength)
            ));
        }
    }
}
