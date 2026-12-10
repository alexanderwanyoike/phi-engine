use std::collections::BTreeSet;

use base64::prelude::{Engine, BASE64_STANDARD};
use gltf::{buffer, image};
use percent_encoding::percent_decode_str;
use phi_asset::{AssetError, AssetPath, DependencyBytes};

use super::invalid;

pub(super) fn dependencies(
    file: &gltf::Gltf,
    path: &AssetPath,
) -> Result<Vec<AssetPath>, AssetError> {
    let images = file.images().filter_map(|image| match image.source() {
        image::Source::Uri { uri, .. } => Some(uri),
        image::Source::View { .. } => None,
    });
    external_paths(buffer_uris(file).chain(images), path)
}

pub(super) fn buffer_dependencies(
    file: &gltf::Gltf,
    path: &AssetPath,
) -> Result<Vec<AssetPath>, AssetError> {
    external_paths(buffer_uris(file), path)
}

fn buffer_uris(file: &gltf::Gltf) -> impl Iterator<Item = &str> {
    file.buffers().filter_map(|buffer| match buffer.source() {
        buffer::Source::Uri(uri) => Some(uri),
        buffer::Source::Bin => None,
    })
}

fn external_paths<'a>(
    uris: impl Iterator<Item = &'a str>,
    path: &AssetPath,
) -> Result<Vec<AssetPath>, AssetError> {
    uris.filter(|uri| !uri.starts_with("data:"))
        .map(|uri| relative_path(path, uri))
        .collect::<Result<BTreeSet<_>, _>>()
        .map(|paths| paths.into_iter().collect())
}

pub(super) fn read(
    file: &gltf::Gltf,
    dependencies: &DependencyBytes,
    path: &AssetPath,
) -> Result<Vec<Vec<u8>>, AssetError> {
    file.buffers()
        .map(|buffer| {
            let data = match buffer.source() {
                buffer::Source::Bin => file
                    .blob
                    .clone()
                    .ok_or_else(|| invalid(path, "Missing GLB binary chunk"))?,
                buffer::Source::Uri(uri) if uri.starts_with("data:") => decode_data_uri(path, uri)?,
                buffer::Source::Uri(uri) => {
                    let dependency = relative_path(path, uri)?;
                    dependencies
                        .get(&dependency)
                        .cloned()
                        .ok_or_else(|| AssetError::Missing {
                            path: dependency.to_string(),
                        })?
                }
            };
            if data.len() < buffer.length() {
                return Err(invalid(
                    path,
                    format!("Buffer{} is shorter than byteLength", buffer.index()),
                ));
            }
            Ok(data)
        })
        .collect()
}

pub(super) fn relative_path(path: &AssetPath, uri: &str) -> Result<AssetPath, AssetError> {
    let uri = percent_decode_str(uri)
        .decode_utf8()
        .map_err(|error| invalid(path, error))?;
    if uri.is_empty() || uri.starts_with('/') || uri.contains([':', '\\', '#', '?', '\0']) {
        return Err(invalid(path, format!("Invalid relative asset URI {uri}")));
    }
    let mut parts: Vec<_> = path.file().as_str().split('/').collect();
    parts.pop();
    for part in uri.split('/') {
        match part {
            "" | "." => {}
            ".." if parts.len() > 1 => {
                parts.pop();
            }
            ".." => return Err(invalid(path, format!("URI {uri} is outside assets/"))),
            part => parts.push(part),
        }
    }
    AssetPath::new(&parts.join("/")).map_err(|error| invalid(path, error))
}

// Bevy's glTF loader decodes data URIs without a file read (MIT or Apache-2.0).
pub(super) fn decode_data_uri(path: &AssetPath, uri: &str) -> Result<Vec<u8>, AssetError> {
    let (header, body) = uri
        .strip_prefix("data:")
        .and_then(|data| data.split_once(','))
        .ok_or_else(|| invalid(path, "Invalid data URI"))?;
    let bytes = percent_decode_str(body).collect::<Vec<_>>();
    if header.ends_with(";base64") {
        BASE64_STANDARD
            .decode(bytes)
            .map_err(|error| invalid(path, error))
    } else {
        Ok(bytes)
    }
}
