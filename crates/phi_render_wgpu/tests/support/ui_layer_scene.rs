//! A black 2D scene with the default post settings, so bloom is on, under interface layers.

use phi_core::{App, Color, Transform2D};
use phi_render::{with_current_frame, GraphicsSettings, Msaa, RenderLevel};
use phi_render_cpu::CpuRenderer;
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{Camera2D, CameraClear, Shape2D, Sprite2D};
use phi_ui::{
    ContainerProps, Element, ElementId, ElementProps, OwnerId, SizeToken, TextProps, TextSize,
    UiColor, UiLayout, UiPlugin, UiRect, UiTree, UiViewport,
};

pub const WIDTH: u32 = 320;
pub const HEIGHT: u32 = 180;
pub const WHITE: u32 = 0xFFFFFF;

/// A white "HH" at title size.
pub fn text(color: u32) -> ElementProps {
    ElementProps::Text(TextProps {
        content: "HH".to_owned(),
        font: None,
        size: TextSize::Token(SizeToken::Title),
        color: UiColor::hex(color),
        outline: None,
        emissive: 1.0,
    })
}

/// A column with this background and a padding of 16 UI units.
pub fn panel(color: u32) -> ElementProps {
    ElementProps::Column(ContainerProps {
        padding: 16.0,
        background: Some(UiColor::hex(color)),
        ..ContainerProps::default()
    })
}

/// An app with the scene and these elements, with the ids 1, 2, 3 and so on in this order.
/// Each element has the parent id that is next to it. A bright sprite at the right side gives
/// the scene its own bloom.
pub fn app(elements: Vec<(Option<u32>, ElementProps)>) -> App {
    let mut app = App::new();
    app.add_plugin(UiPlugin);
    app.world
        .insert_resource(UiViewport::new(WIDTH, HEIGHT, 1.0));
    app.world.insert_resource(Camera2D {
        clear: CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    app.world.insert_resource(GraphicsSettings {
        msaa: Msaa::Off,
        fxaa: false,
        ..Default::default()
    });
    let sprite = app.world.spawn();
    app.world
        .insert_component(sprite, Transform2D::from_xy(4.0, -2.0).with_scale(0.6, 0.6));
    app.world.insert_component(
        sprite,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::WHITE, 2.0, Shape2D::Quad)
        },
    );
    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree");
    for (index, (parent, props)) in elements.into_iter().enumerate() {
        let element = Element {
            parent: parent.map(ElementId),
            owner: OwnerId(1),
            props,
        };
        tree.insert(ElementId(index as u32 + 1), element)
            .expect("a valid element");
    }
    app.tick(1.0 / 60.0);
    app
}

/// The RGBA bytes of the frame, from the CPU renderer on Basic and the GPU on the other levels.
pub fn render(app: &mut App, level: RenderLevel) -> Vec<u8> {
    with_current_frame(&mut app.world, |frame, fonts| {
        if level == RenderLevel::Basic {
            let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).expect("Basic renderer");
            renderer.render(frame, fonts).expect("Basic picture");
            return renderer.rgba().to_vec();
        }
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level))
            .expect("headless renderer");
        assert_eq!(renderer.caps().level, level);
        renderer.render_to_rgba8(frame, fonts).expect("GPU picture")
    })
}

pub fn rect(app: &App, id: u32) -> UiRect {
    app.world
        .get_resource::<UiLayout>()
        .and_then(|layout| layout.rect(ElementId(id)))
        .expect("the element has a layout")
}
