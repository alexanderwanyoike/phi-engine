use std::sync::Arc;

use phi_core::{Color, World};
use phi_render::FrameDesc;
use phi_render_cpu::CpuRenderer;
use phi_scene::Camera2D;
use phi_ui::{
    AreaOutline, DrawLayer, ElementId, FontPath, ShapeKind, SizeToken, TextProps, TextSize,
    UiColor, UiFonts, UiRect, UiShape, UiTextArea, UiViewport,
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
        outline: None,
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
            outline: None,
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

const BANGERS: &str = "fonts/Bangers-Regular.ttf";

/// Draws `GAME OVER` in white Bangers on black, with `outline` under the letters.
fn game_over(outline: Option<AreaOutline>) -> Vec<u8> {
    let mut world = World::new();
    world.insert_resource(Camera2D {
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    let mut frame = FrameDesc::extract(&world);
    let white = UiColor::hex(0xff_ffff);
    let area = UiTextArea {
        emissive: 1.0,
        element: ElementId(2),
        rect: UiRect::new(20.0, 20.0, 360.0, 80.0),
        color: white,
        outline,
    };
    frame.ui.draw_list.layers = vec![DrawLayer {
        layer: ElementId(1),
        order: 0,
        bloom: false,
        graphics: vec![],
        texts: vec![area],
    }];
    let mut fonts = UiFonts::with_fonts([(
        BANGERS,
        include_bytes!("../../phi_ui/tests/fonts/Bangers-Regular.ttf").as_slice(),
    )])
    .expect("Bangers");
    let mut buffer = fonts.text_buffer(
        &TextProps {
            emissive: 1.0,
            font: Some(FontPath::new(BANGERS)),
            content: "GAME OVER".to_owned(),
            size: TextSize::Token(SizeToken::Title),
            color: white,
            outline: None,
        },
        &UiViewport::new(3840, 2160, 1.0),
    );
    buffer.shape_until_scroll(fonts.system_mut(), false);
    frame.ui.texts.insert(area.element, Arc::new(buffer));

    let mut renderer = CpuRenderer::new(400, 120).expect("CPU renderer");
    renderer
        .render(&frame, Some(&mut fonts))
        .expect("draw the outlined text");
    renderer.rgba().to_vec()
}

#[test]
fn basic_draws_the_outline_of_a_text_under_its_letters() {
    let plain = game_over(None);
    let outlined = game_over(Some(AreaOutline {
        width: 4.0,
        color: UiColor::hex(0xff_0000),
    }));

    let pixels = |rgba: &[u8], test: fn(&[u8; 4]) -> bool| {
        rgba.as_chunks::<4>().0.iter().filter(|p| test(p)).count()
    };
    let red = |p: &[u8; 4]| p[0] > 200 && p[1] < 40 && p[2] < 40;
    assert_eq!(pixels(&plain, red), 0);
    assert!(
        pixels(&outlined, red) > 2000,
        "the outline is a ring around each letter"
    );
    let (plain, outlined) = (plain.as_chunks::<4>().0, outlined.as_chunks::<4>().0);
    let covered = plain.iter().filter(|p| p[..3] == [255; 3]).count();
    let kept = plain
        .iter()
        .zip(outlined)
        .filter(|(p, o)| p[..3] == [255; 3] && o[..3] == [255; 3])
        .count();
    assert!(covered > 2000);
    assert_eq!(kept, covered, "the letters draw over their outline");
}
