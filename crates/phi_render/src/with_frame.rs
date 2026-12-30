use phi_core::World;
use phi_scene::{propagate_transforms, visible_in_tree, DebugLineSource, ParticleDraws};
use phi_ui::UiFonts;

use crate::FrameDesc;

/// Gives `draw` the `FrameDesc` resource of the last extract step and the interface fonts of
/// the world. Before the first tick the world has no `FrameDesc`, so `draw` gets the frame of
/// the world as it is now.
pub fn with_frame<T>(
    world: &mut World,
    draw: impl FnOnce(&FrameDesc, Option<&mut UiFonts>) -> T,
) -> T {
    if world.get_resource::<FrameDesc>().is_none() {
        propagate_transforms(world);
        DebugLineSource::refresh(world);
    }
    with_fonts(world, |world, fonts| {
        match world.get_resource::<FrameDesc>() {
            Some(frame) => draw(frame, fonts),
            None => draw(&FrameDesc::extract_propagated(world), fonts),
        }
    })
}

/// Extracts the frame of the world as it is now and gives it to `draw` with the interface
/// fonts. Captures use it, because an RPC request, an MCP tool or a test hook can change the
/// world between two ticks.
pub fn with_current_frame<T>(
    world: &mut World,
    draw: impl FnOnce(&FrameDesc, Option<&mut UiFonts>) -> T,
) -> T {
    propagate_transforms(world);
    DebugLineSource::refresh(world);
    let mut frame = FrameDesc::extract_propagated(world);
    // The extract step moved the particle draws of the last step into its frame.
    if let (None, Some(last)) = (
        world.get_resource::<ParticleDraws>(),
        world.get_resource::<FrameDesc>(),
    ) {
        let particles = last.particles.clone();
        frame.particles = particles.with_layer_bits(world, visible_in_tree);
    }
    with_fonts(world, |_, fonts| draw(&frame, fonts))
}

/// The fonts must be mutable while `draw` also borrows the world for the frame, so the fonts
/// leave the world while `draw` runs.
fn with_fonts<T>(world: &mut World, draw: impl FnOnce(&World, Option<&mut UiFonts>) -> T) -> T {
    let mut fonts = world.remove_resource::<UiFonts>();
    let drawn = draw(world, fonts.as_mut());
    if let Some(fonts) = fonts {
        world.insert_resource(fonts);
    }
    drawn
}
