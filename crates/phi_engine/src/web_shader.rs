//! Paths relative to the game directory, shared by the web build and the browser reader.

use phi_render::RenderLevel;

fn level_name(level: RenderLevel) -> &'static str {
    match level {
        RenderLevel::Full => "full",
        RenderLevel::Standard => "standard",
        RenderLevel::Basic => "basic",
    }
}

pub fn layout_path(file: &str, level: RenderLevel) -> String {
    format!("composed/{file}.{}.json", level_name(level))
}

pub fn source_path(file: &str, usage: &str, level: RenderLevel) -> String {
    format!("composed/{file}.{usage}.{}.wgsl", level_name(level))
}
