/// How a draw site colours an image of a render texture, which holds linear scene colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RenderTextureColour {
    /// The site draws display colours, so the image gets the exposure and the tone map of the
    /// scene.
    ToneMapped,
    /// The site draws into the linear Full scene, whose post pass applies the exposure and the
    /// tone map later.
    Linear,
}
