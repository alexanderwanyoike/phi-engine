//! Draws the frame of an example test on a render level.
// Each test binary uses only a part of these helpers.
#![allow(dead_code)]

use phi_engine::core::App;
use phi_engine::render::{with_frame, FrameDesc, HeadlessRenderer, RenderLevel};
use phi_engine::render_cpu::CpuRenderer;
use phi_engine::ui::UiFonts;

/// The RGBA bytes of the frame, from the CPU renderer on Basic and the GPU on the other levels.
pub fn render(app: &mut App, level: RenderLevel, width: u32, height: u32) -> Vec<u8> {
    with_frame(&mut app.world, |frame, fonts| {
        render_frame(frame, fonts, level, width, height)
    })
}

/// The RGBA bytes of a frame description, as `render` gives them.
pub fn render_frame(
    frame: &FrameDesc,
    fonts: Option<&mut UiFonts>,
    level: RenderLevel,
    width: u32,
    height: u32,
) -> Vec<u8> {
    if level == RenderLevel::Basic {
        let mut renderer = CpuRenderer::new(width, height).expect("Basic renderer");
        renderer.render(frame, fonts).expect("Basic picture");
        return renderer.rgba().to_vec();
    }
    let mut renderer =
        HeadlessRenderer::new_with_level(width, height, Some(level)).expect("headless renderer");
    renderer.render_to_rgba8(frame, fonts).expect("GPU picture")
}
