use phi_core::World;
use phi_ui::UiFonts;

use crate::FrameDesc;

/// Gives `draw` the `FrameDesc` resource of the last extract step and the interface fonts of
/// the world. The window host draws each frame with it. Returns `None` if the world has no
/// `FrameDesc`.
pub fn with_frame<T>(
    world: &mut World,
    draw: impl FnOnce(&FrameDesc, Option<&mut UiFonts>) -> T,
) -> Option<T> {
    lend_fonts(world, |world, fonts| {
        world
            .get_resource::<FrameDesc>()
            .map(|frame| draw(frame, fonts))
    })
}

/// Extracts the frame of the world as it is now and gives it to `draw` with the interface
/// fonts. Captures use it, because an RPC request, an MCP tool or a test hook can change the
/// world between two ticks.
pub fn with_current_frame<T>(
    world: &mut World,
    draw: impl FnOnce(&FrameDesc, Option<&mut UiFonts>) -> T,
) -> T {
    let frame = FrameDesc::extract(world);
    lend_fonts(world, |_, fonts| draw(&frame, fonts))
}

/// `glyphon` needs the font system mutably while the renderer reads the frame, so the fonts
/// leave the world while `draw` runs.
fn lend_fonts<T>(world: &mut World, draw: impl FnOnce(&World, Option<&mut UiFonts>) -> T) -> T {
    let mut fonts = world.remove_resource::<UiFonts>();
    let drawn = draw(world, fonts.as_mut());
    if let Some(fonts) = fonts {
        world.insert_resource(fonts);
    }
    drawn
}
