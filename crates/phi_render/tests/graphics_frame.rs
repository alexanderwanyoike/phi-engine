use phi_core::World;
use phi_render::{FrameDesc, GraphicsSettings, Msaa};

#[test]
fn the_frame_has_the_current_graphics_settings() {
    let mut world = World::new();
    assert_eq!(
        FrameDesc::extract(&world).graphics,
        GraphicsSettings::default()
    );

    let settings = GraphicsSettings {
        msaa: Msaa::Off,
        fxaa: true,
        ..GraphicsSettings::default()
    };
    world.insert_resource(settings);

    assert_eq!(FrameDesc::extract(&world).graphics, settings);
}
