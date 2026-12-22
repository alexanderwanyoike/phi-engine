use thiserror::Error;

use crate::FontPath;

/// A font path that is not in `[ui] fonts` of phi.toml.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error(
    "phi.toml has no font {path}. {} Phi reads phi.toml at start, so restart the game after you \
     add a font.",
    hint(path, known)
)]
pub struct UnknownFont {
    pub path: FontPath,
    /// The font paths of phi.toml, in its order.
    pub known: Vec<FontPath>,
}

fn hint(path: &FontPath, known: &[FontPath]) -> String {
    let known: Vec<&str> = known.iter().map(FontPath::as_str).collect();
    phi_names::known_names_hint(path.as_str(), &known, "Its [ui] fonts list is empty.")
}
