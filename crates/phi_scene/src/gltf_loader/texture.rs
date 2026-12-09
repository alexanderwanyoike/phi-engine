use std::borrow::Cow;

use gltf::{
    image::Source,
    texture::{MagFilter, MinFilter, WrappingMode},
};
use image::ImageFormat;
use phi_asset::{AssetError, AssetPath, DependencyBytes};

use crate::{Image, ImageSampler, ImageSampling, ImageWrap};

use super::{buffers, invalid};

pub(super) fn read(
    texture: gltf::Texture<'_>,
    data: &[Vec<u8>],
    dependencies: &DependencyBytes,
    path: &AssetPath,
) -> Result<Image, AssetError> {
    let (bytes, mime) = match texture.source().source() {
        Source::View { view, mime_type } => {
            let offset = view.offset();
            let end = offset
                .checked_add(view.length())
                .ok_or_else(|| invalid(path, "Image range overflow"))?;
            let bytes = data
                .get(view.buffer().index())
                .and_then(|buffer| buffer.get(offset..end))
                .ok_or_else(|| invalid(path, "Image buffer view is outside its buffer"))?;
            (Cow::Borrowed(bytes), Some(mime_type))
        }
        Source::Uri { uri, mime_type } => {
            let bytes = if uri.starts_with("data:") {
                Cow::Owned(buffers::decode_data_uri(path, uri)?)
            } else {
                let dependency = buffers::relative_path(path, uri)?;
                Cow::Borrowed(
                    dependencies
                        .get(&dependency)
                        .ok_or_else(|| AssetError::Missing {
                            path: dependency.to_string(),
                        })?
                        .as_slice(),
                )
            };
            (bytes, mime_type)
        }
    };
    let format = match mime {
        Some("image/png") => ImageFormat::Png,
        Some("image/jpeg") => ImageFormat::Jpeg,
        Some(other) => return Err(invalid(path, format!("Unsupported image type {other}"))),
        None => image::guess_format(&bytes).map_err(|error| invalid(path, error))?,
    };
    if !matches!(format, ImageFormat::Png | ImageFormat::Jpeg) {
        return Err(invalid(path, "Only PNG and JPEG images are supported"));
    }
    let mut image = Image::decode(&bytes, format).map_err(|error| invalid(path, error))?;
    image.sampler = sampler(texture.sampler());
    Ok(image)
}

fn sampler(sampler: gltf::texture::Sampler<'_>) -> ImageSampler {
    use ImageSampling::{Linear, Nearest};
    let (min_filter, mip_filter, mipmaps) = match sampler
        .min_filter()
        .unwrap_or(MinFilter::LinearMipmapLinear)
    {
        MinFilter::Nearest => (Nearest, Nearest, false),
        MinFilter::Linear => (Linear, Nearest, false),
        MinFilter::NearestMipmapNearest => (Nearest, Nearest, true),
        MinFilter::LinearMipmapNearest => (Linear, Nearest, true),
        MinFilter::NearestMipmapLinear => (Nearest, Linear, true),
        MinFilter::LinearMipmapLinear => (Linear, Linear, true),
    };
    ImageSampler {
        wrap_u: wrap(sampler.wrap_s()),
        wrap_v: wrap(sampler.wrap_t()),
        mag_filter: match sampler.mag_filter().unwrap_or(MagFilter::Linear) {
            MagFilter::Nearest => Nearest,
            MagFilter::Linear => Linear,
        },
        min_filter,
        mip_filter,
        mipmaps,
    }
}

fn wrap(mode: WrappingMode) -> ImageWrap {
    match mode {
        WrappingMode::ClampToEdge => ImageWrap::Clamp,
        WrappingMode::MirroredRepeat => ImageWrap::Mirror,
        WrappingMode::Repeat => ImageWrap::Repeat,
    }
}
