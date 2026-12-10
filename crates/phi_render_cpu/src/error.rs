use phi_ui::ElementId;
use thiserror::Error;

/// A failure to draw or present a frame on the CPU.
#[derive(Debug, Error)]
pub enum CpuRenderError {
    #[error(transparent)]
    Skinning(#[from] phi_render::SkinningError),
    #[error("could not allocate the CPU render target of {width} by {height} pixels")]
    TargetSize { width: u32, height: u32 },
    #[error("the CPU renderer could not restore image {handle:?}: {source}")]
    AssetImage {
        handle: phi_asset::Handle<phi_scene::Image>,
        #[source]
        source: image::ImageError,
    },
    #[error("the CPU renderer needs the interface fonts to draw text")]
    NoFonts,
    #[error("the CPU renderer has no shaped text for interface element {0}")]
    MissingText(ElementId),
    #[cfg(not(target_arch = "wasm32"))]
    #[error("the CPU renderer could not write a picture: {0}")]
    Image(#[from] image::ImageError),
    #[error("the CPU renderer could not present the frame: {0}")]
    Present(String),
}
