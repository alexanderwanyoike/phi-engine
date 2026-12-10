//! Headless pictures of interface text at each size token, read back pixel by pixel.

mod common;

use common::Picture;
use phi_core::App;
use phi_render::with_current_frame;
use phi_render_wgpu::HeadlessRenderer;
use phi_ui::{
    DrawLayer, Element, ElementId, ElementProps, LayerProps, OwnerId, TextProps, TextSize, UiColor,
    UiDrawList, UiFonts, UiLayout, UiPlugin, UiRect, UiTextArea, UiTree, UiViewport,
};

const CHALK: u32 = 0xF2EEE6;
const TOKENS: [TextSize; 3] = [TextSize::Body, TextSize::Heading, TextSize::Title];

/// An app with one layer at the top left that holds the text "HH" at each size token, laid out in a window of this size.
fn text_app(width: u32, height: u32, tokens: &[TextSize]) -> App {
    let mut app = App::new();
    app.add_plugin(UiPlugin);
    app.world
        .insert_resource(UiViewport::new(width, height, 1.0));
    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree");
    let element = |parent: Option<u32>, props| Element {
        parent: parent.map(ElementId),
        owner: OwnerId(1),
        props,
    };
    tree.insert(
        ElementId(1),
        element(None, ElementProps::Layer(LayerProps::default())),
    )
    .expect("a layer is valid");
    for (index, &size) in tokens.iter().enumerate() {
        let text = ElementProps::Text(TextProps {
            content: "HH".to_owned(),
            size,
            color: UiColor::hex(CHALK),
        });
        tree.insert(ElementId(index as u32 + 2), element(Some(1), text))
            .expect("a text is valid");
    }
    app.tick(1.0 / 60.0);
    app
}

fn render(app: &mut App, width: u32, height: u32) -> Picture {
    let mut renderer = HeadlessRenderer::new(width, height).expect("headless renderer");
    Picture {
        width,
        pixels: draw(&mut renderer, app),
    }
}

/// Draws the world of the app as it is now, with its fonts.
fn draw(renderer: &mut HeadlessRenderer, app: &mut App) -> Vec<u8> {
    with_current_frame(&mut app.world, |frame, fonts| {
        renderer.render_to_rgba8(frame, fonts)
    })
    .expect("a frame")
}

fn text_rect(app: &App, index: usize) -> UiRect {
    app.world
        .get_resource::<UiLayout>()
        .and_then(|layout| layout.rect(ElementId(index as u32 + 2)))
        .expect("the text has a layout")
}

/// The rows in the rectangle where the text covers at least half of a pixel. The text is
/// bright on a dark scene, so half the change to the text colour in green is half the cover.
fn ink_rows(picture: &Picture, scene: &Picture, rect: UiRect) -> Vec<u32> {
    let half = |scene_green: u8| (u32::from(scene_green) + ((CHALK >> 8) & 0xFF)) / 2;
    let (left, top) = (rect.x as u32, rect.y as u32);
    let (right, bottom) = (left + rect.width as u32, top + rect.height as u32);
    (top..bottom)
        .filter(|&y| {
            (left..right).any(|x| u32::from(picture.rgb(x, y)[1]) >= half(scene.rgb(x, y)[1]))
        })
        .collect()
}

fn letter_height(picture: &Picture, scene: &Picture, rect: UiRect) -> u32 {
    let rows = ink_rows(picture, scene, rect);
    match (rows.first(), rows.last()) {
        (Some(top), Some(bottom)) => bottom - top + 1,
        _ => 0,
    }
}

#[test]
fn each_size_token_draws_its_text_in_its_element_with_its_letter_height() {
    let (width, height) = (1920, 1080);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let mut app = text_app(width, height, &TOKENS);
    let picture = render(&mut app, width, height);

    for (index, size) in TOKENS.into_iter().enumerate() {
        let rect = text_rect(&app, index);
        let measured = letter_height(&picture, &scene, rect);
        let want = size.letter_height();
        assert!(
            (measured as f32 - want).abs() <= 1.0,
            "{size:?} in {rect:?}: want letters {want} px high, got {measured} px"
        );
    }
}

#[test]
fn body_letters_are_36_pixels_high_at_4k() {
    let (width, height) = (3840, 2160);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let mut app = text_app(width, height, &[TextSize::Body]);
    let picture = render(&mut app, width, height);

    let measured = letter_height(&picture, &scene, text_rect(&app, 0));
    assert!(
        measured.abs_diff(36) <= 1,
        "want letters 36 px high, got {measured} px"
    );
}

#[test]
fn text_changes_no_pixel_far_from_its_element() {
    let (width, height) = (640, 360);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let mut app = text_app(width, height, &TOKENS);
    let picture = render(&mut app, width, height);

    let rects: Vec<UiRect> = (0..TOKENS.len()).map(|i| text_rect(&app, i)).collect();
    // Two pixels of space for the soft edges of the letters.
    let near = |x: u32, y: u32| {
        let (x, y) = (x as f32, y as f32);
        rects.iter().any(|r| {
            x >= r.x - 2.0 && x < r.x + r.width + 2.0 && y >= r.y - 2.0 && y < r.y + r.height + 2.0
        })
    };
    for y in 0..height {
        for x in 0..width {
            if !near(x, y) {
                assert_eq!(
                    picture.rgb(x, y),
                    scene.rgb(x, y),
                    "the pixel at ({x}, {y}) far from the text changed"
                );
            }
        }
    }
}

#[test]
fn a_frame_without_the_fonts_draws_no_text_of_an_earlier_frame() {
    let (width, height) = (640, 360);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let mut app = text_app(width, height, &TOKENS);
    let mut renderer = HeadlessRenderer::new(width, height).expect("headless renderer");
    draw(&mut renderer, &mut app);

    app.world.remove_resource::<UiFonts>();
    let pixels = draw(&mut renderer, &mut app);

    assert!(
        pixels == scene.pixels,
        "the text of the earlier frame was drawn again"
    );
}

#[test]
fn a_text_area_with_no_shaped_text_is_a_text_error_of_the_renderer() {
    let (width, height) = (320, 180);
    let mut app = text_app(width, height, &[]);
    app.world.insert_resource(UiDrawList {
        layers: vec![DrawLayer {
            layer: ElementId(1),
            order: 0,
            shapes: Vec::new(),
            texts: vec![UiTextArea {
                element: ElementId(99),
                rect: UiRect::new(10.0, 10.0, 50.0, 20.0),
                color: UiColor::hex(CHALK),
            }],
        }],
    });

    let mut renderer = HeadlessRenderer::new(width, height).expect("headless renderer");
    draw(&mut renderer, &mut app);

    let error = text_error(&renderer).unwrap_or_default();
    assert!(
        error.contains("99"),
        "no text error for element 99: {error:?}"
    );
}

/// The draw list of the app with one more text area, for an element that the layout does not know.
fn with_unknown_text(app: &App) -> UiDrawList {
    let mut draw_list = app
        .world
        .get_resource::<UiDrawList>()
        .expect("the plugin makes the draw list")
        .clone();
    draw_list.layers[0].texts.push(UiTextArea {
        element: ElementId(99),
        rect: UiRect::new(300.0, 100.0, 50.0, 20.0),
        color: UiColor::hex(CHALK),
    });
    draw_list
}

#[test]
fn the_other_texts_of_a_layer_still_draw_when_one_text_area_has_no_shaped_text() {
    let (width, height) = (640, 360);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let mut app = text_app(width, height, &[TextSize::Body]);
    let draw_list = with_unknown_text(&app);
    app.world.insert_resource(draw_list);

    let picture = render(&mut app, width, height);

    let rect = text_rect(&app, 0);
    assert!(
        !ink_rows(&picture, &scene, rect).is_empty(),
        "the valid text in {rect:?} did not draw"
    );
}

fn text_error(renderer: &HeadlessRenderer) -> Option<String> {
    renderer.ui_status().text_error().map(str::to_owned)
}

#[test]
fn a_frame_that_draws_all_its_text_clears_the_text_error() {
    let (width, height) = (320, 180);
    let mut app = text_app(width, height, &[TextSize::Body]);
    let good = app
        .world
        .get_resource::<UiDrawList>()
        .expect("the plugin makes the draw list")
        .clone();
    let mut renderer = HeadlessRenderer::new(width, height).expect("headless renderer");

    app.world.insert_resource(with_unknown_text(&app));
    draw(&mut renderer, &mut app);
    assert!(
        text_error(&renderer).is_some(),
        "no error for the unknown text"
    );

    app.world.insert_resource(good);
    draw(&mut renderer, &mut app);
    assert_eq!(text_error(&renderer), None);
}

#[test]
fn text_with_no_fonts_is_a_text_error_of_the_renderer() {
    let (width, height) = (320, 180);
    let mut app = text_app(width, height, &[TextSize::Body]);
    app.world.remove_resource::<UiFonts>();

    let mut renderer = HeadlessRenderer::new(width, height).expect("headless renderer");
    draw(&mut renderer, &mut app);

    assert!(
        text_error(&renderer).is_some_and(|error| error.contains("UiFonts")),
        "no error for the missing fonts: {:?}",
        text_error(&renderer)
    );
}

#[test]
fn text_keeps_the_same_pixels_at_both_sample_counts() {
    use phi_render::{GraphicsSettings, Msaa, RenderLevel};

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut app = text_app(320, 180, &TOKENS);
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        app.world.insert_resource(GraphicsSettings {
            msaa: Msaa::Off,
            ..Default::default()
        });
        let plain = draw(&mut renderer, &mut app);
        app.world.resource_or_default::<GraphicsSettings>().msaa = Msaa::X4;
        let smooth = draw(&mut renderer, &mut app);
        assert_eq!(plain, smooth, "{level:?} text");
    }
}

#[test]
fn text_keeps_the_same_pixels_with_fxaa_on_and_off() {
    use phi_render::{GraphicsSettings, Msaa, RenderLevel};

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut app = text_app(320, 180, &TOKENS);
        let mut renderer = HeadlessRenderer::new_with_level(320, 180, Some(level)).unwrap();
        app.world.insert_resource(GraphicsSettings {
            msaa: Msaa::Off,
            fxaa: false,
            ..Default::default()
        });
        let plain = draw(&mut renderer, &mut app);
        app.world.resource_or_default::<GraphicsSettings>().fxaa = true;
        let smooth = draw(&mut renderer, &mut app);
        assert_eq!(plain, smooth, "{level:?} text");
    }
}

#[test]
fn cached_text_reuses_glyphs_across_unchanged_frames_and_updates_on_change() {
    let mut app = text_app(320, 180, &[TextSize::Heading]);
    let mut renderer = HeadlessRenderer::new(320, 180).expect("headless renderer");

    let first = draw(&mut renderer, &mut app);
    let second = draw(&mut renderer, &mut app);
    assert_eq!(first, second, "unchanged text must match frame to frame");

    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree");
    tree.remove(ElementId(2)).expect("remove old text");
    tree.insert(
        ElementId(2),
        Element {
            parent: Some(ElementId(1)),
            owner: OwnerId(1),
            props: ElementProps::Text(TextProps {
                content: "OO".to_owned(),
                size: TextSize::Heading,
                color: UiColor::hex(CHALK),
            }),
        },
    )
    .expect("updated text is valid");
    app.tick(1.0 / 60.0);

    let updated = draw(&mut renderer, &mut app);
    assert_ne!(second, updated, "changed text must invalidate the cache");
}
