use phi_ui::{TextScaleError, UiViewport};
use serde::{Deserialize, Serialize};

/// A text scale that the player can select.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f32", into = "f64")]
pub(super) struct TextScale(pub(super) f32);

impl TryFrom<f32> for TextScale {
    type Error = TextScaleError;

    fn try_from(scale: f32) -> Result<Self, Self::Error> {
        UiViewport::default().set_text_scale(scale)?;
        Ok(Self(scale))
    }
}

impl From<TextScale> for f64 {
    /// Gives the short form, so that a file has `1.1` and not `1.100000023841858`.
    fn from(TextScale(scale): TextScale) -> Self {
        scale.to_string().parse().unwrap_or(Self::from(scale))
    }
}
