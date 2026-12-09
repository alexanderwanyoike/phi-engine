use image::ImageFormat;
use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

use crate::Image;

pub struct ImageLoader;

impl AssetLoader for ImageLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["png", "jpg", "jpeg"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let format = if context.path().extension().eq_ignore_ascii_case("png") {
            ImageFormat::Png
        } else {
            ImageFormat::Jpeg
        };
        let image = Image::decode(bytes, format).map_err(|error| AssetError::Parse {
            path: context.path().to_string(),
            kind: AssetKind::Image,
            cause: error.to_string(),
        })?;
        context.set_asset(image);
        Ok(())
    }
}
