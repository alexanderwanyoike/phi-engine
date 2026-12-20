use std::sync::Arc;

use phi_core::{Color, World};
use phi_render::FrameDesc;
use phi_render_cpu::CpuRenderer;
use phi_scene::Camera2D;
use phi_ui::{
    DrawLayer, ElementId, ShapeKind, SizeToken, TextProps, TextSize, UiColor, UiFonts, UiRect,
    UiShape, UiTextArea, UiViewport,
};

#[test]
fn unavailable_text_leaves_other_interface_elements_visible() {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    let mut frame = FrameDesc::extract(&world);
    let white = UiColor::hex(0xff_ffff);
    let label = UiTextArea {
        element: ElementId(4),
        rect: UiRect::new(4.0, 26.0, 40.0, 32.0),
        color: white,
        emissive: 1.0,
    };
    frame.ui.draw_list.layers = vec![
        DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: vec![],
            texts: vec![
                UiTextArea {
                    element: ElementId(2),
                    ..label
                },
                UiTextArea {
                    element: ElementId(5),
                    ..label
                },
            ],
        },
        DrawLayer {
            layer: ElementId(3),
            order: 1,
            bloom: false,
            graphics: vec![UiShape {
                kind: ShapeKind::Rect,
                rect: UiRect::new(4.0, 4.0, 16.0, 16.0),
                color: white,
                corner_radius: 0.0,
            }
            .into()],
            texts: vec![label],
        },
    ];
    let mut fonts = UiFonts::new();
    let mut buffer = fonts.text_buffer(
        &TextProps {
            font: None,
            content: "Ready".to_owned(),
            size: TextSize::Token(SizeToken::Body),
            color: white,
            emissive: 1.0,
        },
        &UiViewport::default(),
    );
    buffer.shape_until_scroll(fonts.system_mut(), false);
    frame.ui.texts.insert(label.element, Arc::new(buffer));

    let mut renderer = CpuRenderer::new(96, 64).expect("CPU renderer");
    renderer
        .render(&frame, Some(&mut fonts))
        .expect("draw the later layer after missing text");
    let shape_pixel = (8 * 96 + 8) * 4;
    assert_eq!(&renderer.rgba()[shape_pixel..shape_pixel + 4], &[255; 4]);
    assert_eq!(
        renderer.ui_status().text_error(),
        Some("the CPU renderer has no shaped text for interface element 2")
    );
    assert!(renderer.rgba()[26 * 96 * 4..]
        .as_chunks::<4>()
        .0
        .iter()
        .any(|pixel| pixel[0] > 180));

    renderer
        .render(&frame, None)
        .expect("draw the shapes without fonts");
    assert_eq!(&renderer.rgba()[shape_pixel..shape_pixel + 4], &[255; 4]);
    assert_eq!(
        renderer.ui_status().text_error(),
        Some("the CPU renderer needs the interface fonts to draw text")
    );
    assert!(renderer.rgba()[26 * 96 * 4..]
        .as_chunks::<4>()
        .0
        .iter()
        .all(|pixel| pixel[0] < 180));

    frame.ui.draw_list.layers[0].texts.clear();
    renderer
        .render(&frame, Some(&mut fonts))
        .expect("draw the repaired frame");
    assert_eq!(renderer.ui_status().text_error(), None);
}
