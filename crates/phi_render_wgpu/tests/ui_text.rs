//! Headless pictures of interface text at each size token, read back pixel by pixel.

mod common;

use common::Picture;
use phi_core::App;
use phi_render::{with_current_frame, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_ui::{
    DrawLayer, Element, ElementId, ElementProps, FontPath, LayerProps, OwnerId, SizeToken,
    TextOutline, TextProps, TextSize, UiColor, UiDrawList, UiFonts, UiLayout, UiPlugin, UiRect,
    UiTextArea, UiTree, UiViewport,
};

const CHALK: u32 = 0xF2EEE6;
const TOKENS: [SizeToken; 3] = [SizeToken::Body, SizeToken::Heading, SizeToken::Title];

/// An app with one layer at the top left that holds the text "HH" at each size token, laid out in a window of this size.
fn text_app(width: u32, height: u32, tokens: &[SizeToken]) -> App {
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
            font: None,
            content: "HH".to_owned(),
            size: TextSize::Token(size),
            color: UiColor::hex(CHALK),
            outline: None,
            emissive: 1.0,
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
    let mut app = text_app(width, height, &[SizeToken::Body]);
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
            bloom: false,
            graphics: Vec::new(),
            texts: vec![UiTextArea {
                element: ElementId(99),
                rect: UiRect::new(10.0, 10.0, 50.0, 20.0),
                color: UiColor::hex(CHALK),
                outline: None,
                emissive: 1.0,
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
        outline: None,
        emissive: 1.0,
    });
    draw_list
}

#[test]
fn the_other_texts_of_a_layer_still_draw_when_one_text_area_has_no_shaped_text() {
    let (width, height) = (640, 360);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let mut app = text_app(width, height, &[SizeToken::Body]);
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
    let mut app = text_app(width, height, &[SizeToken::Body]);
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
    let mut app = text_app(width, height, &[SizeToken::Body]);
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

const EXO_PATH: &str = "fonts/Exo2-Regular.ttf";

/// The texts of `text_app` with this content in Exo 2 (SIL OFL 1.1), a project font.
fn exo_app(width: u32, height: u32, content: &str) -> App {
    let mut app = text_app(width, height, &TOKENS);
    let exo = include_bytes!("../../phi_ui/tests/fonts/Exo2-Variable.ttf");
    let fonts = UiFonts::with_fonts([(EXO_PATH, exo.as_slice())]).expect("Exo 2 loads");
    app.world.insert_resource(fonts);
    let tree = app.world.get_resource_mut::<UiTree>().expect("the tree");
    for (index, &size) in TOKENS.iter().enumerate() {
        let text = ElementProps::Text(TextProps {
            content: content.to_owned(),
            font: Some(FontPath::new(EXO_PATH)),
            size: TextSize::Token(size),
            color: UiColor::hex(CHALK),
            outline: None,
            emissive: 1.0,
        });
        tree.update(ElementId(index as u32 + 2), text)
            .expect("the text exists");
    }
    app.tick(1.0 / 60.0);
    app
}

/// The browser rule (CSS ink overflow), as in the Godot `Label`: the element is one line box from
/// the ascent and descent of the face, and glyph ink past them draws in full outside the element.
/// Exo 2 has descenders below its hhea descent, so a title in Exo 2 has ink under its element.
#[test]
fn the_descenders_of_a_project_font_draw_in_full_below_a_line_box_of_the_face_metrics() {
    let (width, height) = (640, 360);
    let mut scene_app = text_app(width, height, &[]);
    let scene = render(&mut scene_app, width, height);
    let content = "gypj";
    let mut app = exo_app(width, height, content);
    let picture = render(&mut app, width, height);

    let title = TOKENS.len() - 1;
    let rect = text_rect(&app, title);
    let viewport = UiViewport::new(width, height, 1.0);
    let props = TextProps {
        content: content.to_owned(),
        font: Some(FontPath::new(EXO_PATH)),
        size: TextSize::Token(TOKENS[title]),
        color: UiColor::hex(CHALK),
        outline: None,
        emissive: 1.0,
    };
    let fonts = app.world.get_resource_mut::<UiFonts>().expect("the fonts");
    let line_height = fonts.text_buffer(&props, &viewport).metrics().line_height;
    assert!(
        (rect.height - line_height.round()).abs() <= 1.0,
        "the element is {} px high, and a line of Exo 2 is {line_height} px",
        rect.height
    );

    // Rounded out, so that a clip to the element rect could leave no ink on these rows.
    let (top, bottom) = (rect.y.floor() as u32, (rect.y + rect.height).ceil() as u32);
    let (left, right) = (rect.x.floor() as u32, (rect.x + rect.width).ceil() as u32);
    let inked = |x: u32, y: u32| picture.rgb(x, y) != scene.rgb(x, y);
    let ink_below = (bottom..height)
        .filter(|&y| (left..right).any(|x| inked(x, y)))
        .count();
    assert!(
        ink_below >= 1,
        "the descenders have no ink below the element, so they are cut"
    );
    for y in top..height {
        for x in (0..left).chain(right..width) {
            assert!(
                !inked(x, y),
                "the pixel at ({x}, {y}) left or right of the title has ink"
            );
        }
    }
}

const RED: UiColor = UiColor::hex(0xff_0000);

/// The app of `text_app` with one title "HO", with this outline.
fn outlined_app(width: u32, height: u32, outline: Option<TextOutline>) -> App {
    outlined_text_app(width, height, "HO", outline)
}

/// The app of `text_app` with one title of this content and outline.
fn outlined_text_app(width: u32, height: u32, content: &str, outline: Option<TextOutline>) -> App {
    let mut app = text_app(width, height, &[SizeToken::Title]);
    let tree = app.world.get_resource_mut::<UiTree>().expect("the tree");
    let text = ElementProps::Text(TextProps {
        emissive: 1.0,
        content: content.to_owned(),
        font: None,
        size: TextSize::Token(SizeToken::Title),
        color: UiColor::hex(CHALK),
        outline,
    });
    tree.update(ElementId(2), text).expect("the text exists");
    app.tick(1.0 / 60.0);
    app
}

fn render_at(app: &mut App, (width, height): (u32, u32), level: RenderLevel) -> Picture {
    let mut renderer =
        HeadlessRenderer::new_with_level(width, height, Some(level)).expect("headless renderer");
    Picture {
        width,
        pixels: draw(&mut renderer, app),
    }
}

fn is_red(pixel: &[u8]) -> bool {
    pixel[0] > 200 && pixel[1] < 60 && pixel[2] < 60
}

#[test]
fn an_outlined_letter_has_outline_coloured_pixels_around_it_on_full_and_standard() {
    let size = (320, 180);
    let outline = TextOutline {
        width: 4.0,
        color: RED,
    };
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let plain = render_at(&mut outlined_app(size.0, size.1, None), size, level);
        let outlined = render_at(
            &mut outlined_app(size.0, size.1, Some(outline)),
            size,
            level,
        );

        let red = |picture: &Picture| picture.pixels.chunks(4).filter(|p| is_red(p)).count();
        assert_eq!(red(&plain), 0, "{level:?}");
        assert!(
            red(&outlined) > 400,
            "{level:?}: the outline is a ring around each letter, got {} red pixels",
            red(&outlined)
        );
        let chalk = [CHALK >> 16, (CHALK >> 8) & 0xFF, CHALK & 0xFF].map(|c| c as u8);
        let letters = plain.pixels.chunks(4).filter(|p| p[..3] == chalk).count();
        let kept = plain
            .pixels
            .chunks(4)
            .zip(outlined.pixels.chunks(4))
            .filter(|(p, o)| p[..3] == chalk && o[..3] == chalk)
            .count();
        assert!(letters > 100, "{level:?}");
        assert_eq!(
            kept, letters,
            "{level:?}: the letters draw over their outline"
        );
    }
}

/// Glyphon draws all custom glyphs of a text area before its letters, so the outline of the
/// second line, which reaches up into the descenders of the first line, is under them.
#[test]
fn the_outline_of_the_next_line_is_under_the_letters_of_the_line_above() {
    let size = (1920, 1080);
    let outline = Some(TextOutline {
        width: TextOutline::MAX_WIDTH,
        color: RED,
    });
    let chalk = [CHALK >> 16, (CHALK >> 8) & 0xFF, CHALK & 0xFF].map(|c| c as u8);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let render = |content: &str, outline| {
            render_at(
                &mut outlined_text_app(size.0, size.1, content, outline),
                size,
                level,
            )
        };
        let first_line = render("gy\n ", None);
        let next_outline = render(" \nÉÅ", outline);
        let both = render("gy\nÉÅ", outline);

        let letters: Vec<usize> = first_line
            .pixels
            .chunks(4)
            .enumerate()
            .filter(|(_, pixel)| pixel[..3] == chalk)
            .map(|(index, _)| index * 4)
            .collect();
        assert!(letters.len() > 100, "{level:?}");
        let touched = letters
            .iter()
            .filter(|&&index| is_red(&next_outline.pixels[index..]))
            .count();
        assert!(
            touched > 0,
            "{level:?}: the outline of the second line does not reach the letters of the first"
        );
        let kept = letters
            .iter()
            .filter(|&&index| both.pixels[index..index + 3] == chalk)
            .count();
        assert_eq!(
            kept,
            letters.len(),
            "{level:?}: {touched} letter pixels of the first line are under the outline of the \
             second, and the letters must draw over it"
        );
    }
}

/// The colour that a pixel of an outlined title is near to. A soft edge is near to none, because
/// each level blends the edges in its own way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Class {
    Scene,
    Outline,
    Letter,
    Edge,
}

/// The class of each pixel of an outlined title on one level.
fn classes(level: Option<RenderLevel>, size: (u32, u32), outline: TextOutline) -> Vec<Class> {
    let mut app = outlined_app(size.0, size.1, Some(outline));
    let pixels = match level {
        Some(level) => render_at(&mut app, size, level).pixels,
        None => {
            let mut renderer =
                phi_render_cpu::CpuRenderer::new(size.0, size.1).expect("Basic renderer");
            with_current_frame(&mut app.world, |frame, fonts| {
                renderer
                    .render(frame, fonts)
                    .map(|()| renderer.rgba().to_vec())
            })
            .expect("a Basic frame")
        }
    };
    let scene = [pixels[0], pixels[1], pixels[2]];
    let outline = [255, 0, 0];
    let letter = [CHALK >> 16, (CHALK >> 8) & 0xFF, CHALK & 0xFF].map(|c| c as u8);
    // 48 of 255 in each channel.
    const NEAR: u32 = 3 * 48 * 48;
    let distance = |pixel: &[u8], colour: [u8; 3]| -> u32 {
        (0..3)
            .map(|c| u32::from(pixel[c].abs_diff(colour[c])).pow(2))
            .sum()
    };
    pixels
        .chunks(4)
        .map(|pixel| {
            [
                (Class::Scene, scene),
                (Class::Outline, outline),
                (Class::Letter, letter),
            ]
            .into_iter()
            .find(|&(_, colour)| distance(pixel, colour) < NEAR)
            .map_or(Class::Edge, |(class, _)| class)
        })
        .collect()
}

#[test]
fn full_standard_and_basic_draw_the_same_outline() {
    let size = (640, 360);
    let outline = TextOutline {
        width: 8.0,
        color: RED,
    };
    let basic = classes(None, size, outline);
    let count = |classes: &[Class], class| classes.iter().filter(|&&c| c == class).count();
    let drawn = basic.len() - count(&basic, Class::Scene);
    assert!(
        count(&basic, Class::Outline) > 300 && count(&basic, Class::Letter) > 300,
        "Basic draws the outline and the letters of the title"
    );
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let gpu = classes(Some(level), size, outline);
        let different = gpu
            .iter()
            .zip(&basic)
            .filter(|&(&a, &b)| a != b && a != Class::Edge && b != Class::Edge)
            .count();
        assert!(
            different * 20 <= drawn,
            "{level:?} and Basic give another colour to {different} of {drawn} pixels"
        );
        // A pixel that is an edge on one side does not count above, so an outline in a wrong
        // colour, which is near no class, must fail here. The tolerance is a fifth because the
        // GPU levels blend the letter edges less softly: 496 letter pixels to 424 on Basic.
        for class in [Class::Outline, Class::Letter] {
            let (gpu_count, basic_count) = (count(&gpu, class), count(&basic, class));
            assert!(
                gpu_count.abs_diff(basic_count) * 5 <= basic_count,
                "{level:?} has {gpu_count} {class:?} pixels and Basic has {basic_count}"
            );
        }
    }
}

/// A bloom layer draws into the scene with the text of its own draw site, so its outline needs
/// the outline masks of that site.
#[test]
fn an_outlined_letter_in_a_bloom_layer_on_full_has_outline_coloured_pixels_around_it() {
    let size = (320, 180);
    let mut app = outlined_app(
        size.0,
        size.1,
        Some(TextOutline {
            width: 4.0,
            color: RED,
        }),
    );
    let tree = app.world.get_resource_mut::<UiTree>().expect("the tree");
    let layer = ElementProps::Layer(LayerProps {
        bloom: true,
        ..LayerProps::default()
    });
    tree.update(ElementId(1), layer).expect("the layer exists");
    app.tick(1.0 / 60.0);
    let bloom_layers = with_current_frame(&mut app.world, |frame, _| {
        frame
            .ui
            .draw_list
            .layers
            .iter()
            .filter(|layer| layer.bloom)
            .count()
    });
    assert_eq!(bloom_layers, 1, "the text is in a bloom layer");

    let picture = render_at(&mut app, size, RenderLevel::Full);
    let red = picture.pixels.chunks(4).filter(|p| is_red(p)).count();
    assert!(
        red > 400,
        "the outline is a ring around each letter, got {red} red pixels"
    );
}
