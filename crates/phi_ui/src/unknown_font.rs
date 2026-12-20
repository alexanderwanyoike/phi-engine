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
    if known.is_empty() {
        return "Its [ui] fonts list is empty.".to_owned();
    }
    let known: Vec<&str> = known.iter().map(FontPath::as_str).collect();
    let list = format!("It has {}.", known.join(", "));
    match phi_scene::nearest_name(path.as_str(), &known) {
        Some(nearest) => format!("{list} Did you mean {nearest}?"),
        None => list,
    }
}
