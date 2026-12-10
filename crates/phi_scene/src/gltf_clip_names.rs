use thiserror::Error;

#[derive(Debug, Error)]
pub enum GltfClipNamesError {
    #[error("invalid GLB header length")]
    HeaderLength,
    #[error(transparent)]
    Container(#[from] gltf::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
}

/// Lists the clip names in file order without decoding any buffer data.
///
/// # Errors
/// Returns an error for invalid GLB framing or glTF JSON.
pub fn gltf_clip_names(bytes: &[u8]) -> Result<Vec<String>, GltfClipNamesError> {
    let container;
    let json = if bytes.starts_with(b"glTF") {
        let length = bytes
            .get(8..12)
            .and_then(|value| <[u8; 4]>::try_from(value).ok())
            .map(u32::from_le_bytes)
            .ok_or(GltfClipNamesError::HeaderLength)?;
        if length < 12 {
            return Err(GltfClipNamesError::HeaderLength);
        }
        // Borrow the JSON chunk without making the Gltf parser own the whole BIN chunk.
        container = gltf::binary::Glb::from_slice(bytes)?;
        container.json.as_ref()
    } else {
        bytes
    };
    let root: gltf::json::Root = serde_json::from_slice(json)?;
    Ok(root
        .animations
        .iter()
        .enumerate()
        .map(|(index, animation)| animation_name(index, animation.name.as_deref()))
        .collect())
}

pub(crate) fn animation_name(index: usize, name: Option<&str>) -> String {
    name.map(str::to_owned)
        .unwrap_or_else(|| format!("Animation{index}"))
}
