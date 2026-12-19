use phi_asset::{AssetError, AssetKind, AssetLoader, DependencyBytes, LoadContext};

use crate::CubeMap;

const TEXEL_BYTES: usize = 8;

pub struct CubeMapLoader;

impl AssetLoader for CubeMapLoader {
    fn extensions(&self) -> &'static [&'static str] {
        &["ktx2"]
    }

    fn load(
        &self,
        bytes: &[u8],
        _: &DependencyBytes,
        context: &mut LoadContext,
    ) -> Result<(), AssetError> {
        let path = context.path().to_string();
        let parse = |cause: String| AssetError::Parse {
            path: path.clone(),
            kind: AssetKind::CubeMap,
            cause,
        };
        let unsupported = |cause: &str| AssetError::Unsupported {
            path: path.clone(),
            cause: cause.to_owned(),
        };
        let needs_cube = || {
            unsupported(
                "needs a cube with R16G16B16A16_SFLOAT. Export it with -targetFormat \
                 R16G16B16A16_SFLOAT.",
            )
        };
        let reader = ktx2::Reader::new(bytes).map_err(|error| match error {
            ktx2::ParseError::ZeroWidth | ktx2::ParseError::ZeroFaceCount => needs_cube(),
            error => parse(error.to_string()),
        })?;
        let header = reader.header();
        if header.supercompression_scheme.is_some() {
            return Err(unsupported(
                "Phi reads KTX2 files with no supercompression. The glTF IBL Sampler writes such \
                 files.",
            ));
        }
        let is_cube = header.face_count == 6
            && header.layer_count <= 1
            && header.pixel_depth == 0
            && header.pixel_height == header.pixel_width
            // The reader refuses a width of 0, so ilog2 has a value.
            && header.level_count <= header.pixel_width.ilog2() + 1
            && header.format == Some(ktx2::Format::R16G16B16A16_SFLOAT);
        if !is_cube {
            return Err(needs_cube());
        }
        let size = header.pixel_width;
        let levels = reader
            .levels()
            .enumerate()
            .map(|(mip, level)| {
                let side = (size >> mip).max(1) as usize;
                let needed = 6 * side * side * TEXEL_BYTES;
                if level.data.len() == needed {
                    Ok(level.data.to_vec())
                } else {
                    Err(parse(format!(
                        "level {mip} has {} bytes, but six faces of {side} by {side} texels need \
                         {needed}",
                        level.data.len()
                    )))
                }
            })
            .collect::<Result<_, _>>()?;
        context.set_asset(CubeMap::new(context.path().clone(), size, levels));
        Ok(())
    }
}
