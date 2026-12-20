use cosmic_text::Fallback;
use unicode_script::Script;

use crate::fonts::FAMILY;

/// The fallback order of interface text. A letter that the selected face does not have comes from
/// the engine font, then from the other faces by the match key of cosmic-text: the nearest
/// weight, stretch and style, with the load order (the order of phi.toml) for ties. Unlike
/// `PlatformFallback`, it names no system family, so the order is the same on each platform.
pub(crate) struct PhiFallback;

impl Fallback for PhiFallback {
    fn common_fallback(&self) -> &[&'static str] {
        &[FAMILY]
    }

    fn forbidden_fallback(&self) -> &[&'static str] {
        &[]
    }

    fn script_fallback(&self, _script: Script, _locale: &str) -> &[&'static str] {
        &[]
    }
}
