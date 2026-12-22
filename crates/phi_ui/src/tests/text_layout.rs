use std::io::{self, Write};
use std::sync::{Arc, Mutex};

use cosmic_text::Buffer;

use super::support::{child, h_height, layer, layout_of, rect_of, text, tree_of};
use crate::fonts::SEMI_BOLD;
use crate::{
    ElementId, ElementProps, FontPath, LayerProps, SizeToken, TextProps, TextSize, UiColor,
    UiFonts, UiLayout, UiRect, UiViewport,
};

/// The rectangle of one text element in a layer at the top left of a window of this size.
fn text_rect(content: &str, size: SizeToken, width: u32, height: u32) -> UiRect {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(1, text(content, size)),
    ]);
    rect_of(&layout_of(&tree, width, height), 2)
}

fn line_height(size: SizeToken, viewport: UiViewport) -> f32 {
    UiFonts::new()
        .metrics(TextSize::Token(size), &viewport)
        .line_height
}

#[test]
fn a_text_element_gets_the_size_of_its_text_from_the_layout() {
    let rect = text_rect("Night 1 of 3", SizeToken::Body, 1920, 1080);
    assert!(rect.width > 0.0, "no width: {rect:?}");
    assert_eq!(
        rect.height,
        line_height(SizeToken::Body, UiViewport::default()).round(),
        "{rect:?}"
    );
}

#[test]
fn a_larger_size_token_gives_a_larger_text_element() {
    let body = text_rect("Paused", SizeToken::Body, 1920, 1080);
    let title = text_rect("Paused", SizeToken::Title, 1920, 1080);
    assert!(title.width > body.width, "body {body:?}, title {title:?}");
    assert!(title.height > body.height, "body {body:?}, title {title:?}");
}

#[test]
fn a_line_break_starts_a_new_line() {
    let rect = text_rect("Paused\nPress Escape", SizeToken::Body, 1920, 1080);
    assert_eq!(
        rect.height,
        (2.0 * line_height(SizeToken::Body, UiViewport::default())).round(),
        "{rect:?}"
    );
}

#[test]
fn long_text_wraps_in_the_width_of_the_screen() {
    let long = "The lamps go out one by one, and the warden must light each lamp again before the Glooms reach the gates of the courtyard";
    // At 640x360 the scale is 0.75, so the layer has 640 - 2 x 24 pixels.
    let rect = text_rect(long, SizeToken::Body, 640, 360);
    assert!(
        rect.width <= 592.0,
        "the text is wider than the screen: {rect:?}"
    );
    assert!(rect.height > 33.0, "the text has only one line: {rect:?}");
}

/// A test face with an H of 640 units in an em of 1000 and no cap height in its OS/2 table.
const CAP_FROM_H: &[u8] = include_bytes!("../../tests/fonts/CapFromH-Regular.ttf");
const DISPLAY: &str = "fonts/Display-Regular.ttf";

/// The shaped text of one text element in `font`, after one layout in this viewport.
fn shaped_text(
    fonts: &mut UiFonts,
    content: &str,
    font: Option<&str>,
    viewport: UiViewport,
) -> Arc<Buffer> {
    let tree = tree_of(vec![
        layer(LayerProps::default()),
        child(
            1,
            ElementProps::Text(TextProps {
                content: content.to_owned(),
                font: font.map(FontPath::new),
                size: TextSize::Token(SizeToken::Body),
                color: UiColor::hex(0xF2EEE6),
                outline: None,
                emissive: 1.0,
            }),
        ),
    ]);
    let mut layout = UiLayout::default();
    layout.update(&tree, &viewport, fonts);
    Arc::clone(layout.text(ElementId(2)).expect("the text has a layout"))
}

/// The id of the face of this family in the font database.
fn face_id(fonts: &mut UiFonts, family: &str) -> cosmic_text::fontdb::ID {
    fonts
        .system_mut()
        .db()
        .faces()
        .find(|face| face.families.iter().any(|(name, _)| name == family))
        .map(|face| face.id)
        .unwrap_or_else(|| panic!("no face of {family}"))
}

fn glyph_faces(buffer: &Buffer) -> Vec<cosmic_text::fontdb::ID> {
    buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
        .collect()
}

#[test]
fn a_text_in_a_project_font_uses_that_face_with_18_pixel_capitals_at_1080p() {
    let mut fonts = UiFonts::with_fonts([(DISPLAY, CAP_FROM_H)]).expect("the test font loads");
    let buffer = shaped_text(&mut fonts, "HoHo", Some(DISPLAY), UiViewport::default());
    let display = face_id(&mut fonts, "Cap From H");
    let faces = glyph_faces(&buffer);
    assert_eq!(
        faces, [display; 4],
        "the glyphs are not in the project face"
    );
    let capitals = buffer.metrics().font_size * 0.64;
    assert!(
        (capitals - 18.0).abs() < 0.01,
        "the capitals are {capitals} pixels high"
    );
}

/// The log lines of `run`.
fn logged(run: impl FnOnce()) -> String {
    struct Log(Arc<Mutex<Vec<u8>>>);
    impl Write for Log {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().write(data)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
    let buffer = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&buffer);
    let subscriber = tracing_subscriber::fmt()
        .without_time()
        .with_ansi(false)
        .with_writer(move || Log(Arc::clone(&output)))
        .finish();
    tracing::subscriber::with_default(subscriber, run);
    let bytes = buffer.lock().unwrap().clone();
    String::from_utf8(bytes).unwrap()
}

#[test]
fn a_text_with_an_unknown_font_uses_the_engine_font_and_logs_one_error_for_the_path() {
    let mut fonts = UiFonts::with_fonts([(DISPLAY, CAP_FROM_H)]).expect("the test font loads");
    let unknown = Some("fonts/Bangers-Regular.ttf");
    let mut buffers = Vec::new();
    let log = logged(|| {
        for width in [1920, 1280] {
            let viewport = UiViewport::new(width, 1080, 1.0);
            buffers.push(shaped_text(&mut fonts, "HoHo", unknown, viewport));
        }
    });
    let hanken = face_id(&mut fonts, "Hanken Grotesk");
    for buffer in &buffers {
        assert!(glyph_faces(buffer).iter().all(|&face| face == hanken));
    }
    let errors: Vec<&str> = log.lines().filter(|line| line.contains("ERROR")).collect();
    assert_eq!(errors.len(), 1, "{log}");
    assert!(
        errors[0].contains("phi.toml has no font fonts/Bangers-Regular.ttf"),
        "{log}"
    );
}

/// Exo 2 (SIL OFL 1.1). Its OS/2 cap height is 690 units in an em of 1000.
const EXO_2: &[u8] = include_bytes!("../../tests/fonts/Exo2-Variable.ttf");
const EXO_PATH: &str = "fonts/Exo2-Regular.ttf";

/// Bangers (SIL OFL 1.1), a display face with wide glyphs.
const BANGERS: &[u8] = include_bytes!("../../tests/fonts/Bangers-Regular.ttf");
const BANGERS_PATH: &str = "fonts/Bangers-Regular.ttf";
/// The OS/2 cap height of Bangers: 721 units in an em of 1000.
const BANGERS_CAP_HEIGHT: f32 = 0.721;

#[test]
fn bangers_and_the_engine_font_have_18_pixel_capitals_at_1080p() {
    let mut fonts = UiFonts::with_fonts([(BANGERS_PATH, BANGERS)]).expect("Bangers loads");
    let bangers = shaped_text(
        &mut fonts,
        "Night",
        Some(BANGERS_PATH),
        UiViewport::default(),
    );
    let bangers_id = face_id(&mut fonts, "Bangers");
    assert!(glyph_faces(&bangers).iter().all(|&face| face == bangers_id));
    let capitals = bangers.metrics().font_size * BANGERS_CAP_HEIGHT;
    assert!(
        (capitals - 18.0).abs() < 0.01,
        "Bangers capitals are {capitals} px"
    );

    let engine = shaped_text(&mut fonts, "Night", None, UiViewport::default());
    let hanken = face_id(&mut fonts, "Hanken Grotesk");
    assert!(glyph_faces(&engine).iter().all(|&face| face == hanken));
    let capitals = engine.metrics().font_size * 0.697;
    assert!(
        (capitals - 18.0).abs() < 0.01,
        "Hanken Grotesk capitals are {capitals} px"
    );
}

#[test]
fn a_long_line_in_a_project_font_wraps_in_the_screen_at_720p_1080p_and_text_scale_2() {
    let long = "The lamps go out one by one, and the warden must light each lamp again before the Glooms reach the gates of the courtyard";
    let mut fonts = UiFonts::with_fonts([(BANGERS_PATH, BANGERS)]).expect("Bangers loads");
    let larger_text = UiViewport {
        text_scale: 2.0,
        ..UiViewport::default()
    };
    for viewport in [
        UiViewport::new(1280, 720, 1.0),
        UiViewport::default(),
        larger_text,
    ] {
        let tree = tree_of(vec![
            layer(LayerProps::default()),
            child(
                1,
                ElementProps::Text(TextProps {
                    content: long.to_owned(),
                    font: Some(FontPath::new(BANGERS_PATH)),
                    size: TextSize::Token(SizeToken::Body),
                    color: UiColor::hex(0xF2EEE6),
                    outline: None,
                    emissive: 1.0,
                }),
            ),
        ]);
        let mut layout = UiLayout::default();
        layout.update(&tree, &viewport, &mut fonts);
        let rect = layout.rect(ElementId(2)).expect("the text has a layout");
        // A layer keeps 32 UI units from each edge.
        let room = viewport.width as f32 - 64.0 * viewport.scale();
        assert!(
            rect.width <= room,
            "{rect:?} is wider than {room} px at {viewport:?}"
        );
        let buffer = layout.text(ElementId(2)).expect("the text is shaped");
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                assert!(
                    glyph.x >= 0.0 && glyph.x + glyph.w <= rect.width,
                    "a glyph box from {} to {} px is outside the {} px of the text at {viewport:?}",
                    glyph.x,
                    glyph.x + glyph.w,
                    rect.width
                );
            }
        }
    }
}

#[test]
fn a_project_font_kerns_its_letter_pairs() {
    let mut fonts = UiFonts::with_fonts([(EXO_PATH, EXO_2)]).expect("Exo 2 loads");
    let width = |fonts: &mut UiFonts, content: &str| {
        let buffer = shaped_text(fonts, content, Some(EXO_PATH), UiViewport::default());
        buffer.layout_runs().map(|run| run.line_w).sum::<f32>()
    };
    let pair = width(&mut fonts, "AV");
    let apart = width(&mut fonts, "A") + width(&mut fonts, "V");
    assert!(pair < apart, "AV is {pair} px, and A and V are {apart} px");
}

#[test]
fn a_text_with_size_64_has_64_pixel_capitals_at_1080p() {
    let mut fonts = UiFonts::with_fonts([(DISPLAY, CAP_FROM_H)]).expect("the test font loads");
    // Text of this size uses the semi-bold engine face.
    for (font, file) in [(None, SEMI_BOLD), (Some(DISPLAY), CAP_FROM_H)] {
        let tree = tree_of(vec![
            layer(LayerProps::default()),
            child(
                1,
                ElementProps::Text(TextProps {
                    content: "HoHo".to_owned(),
                    font: font.map(FontPath::new),
                    size: TextSize::Height(64.0),
                    color: UiColor::hex(0xF2EEE6),
                    outline: None,
                    emissive: 1.0,
                }),
            ),
        ]);
        let mut layout = UiLayout::default();
        layout.update(&tree, &UiViewport::default(), &mut fonts);
        let buffer = layout.text(ElementId(2)).expect("the text has a layout");
        let capitals = h_height(file, buffer.metrics().font_size);
        assert!(
            (capitals - 64.0).abs() < 0.05,
            "the capitals in {font:?} are {capitals} px"
        );
    }
}

#[test]
fn engine_text_below_24_3_is_regular_and_from_24_3_is_semi_bold() {
    let mut fonts = UiFonts::new();
    let regular = face_id(&mut fonts, "Hanken Grotesk");
    let semi_bold = fonts
        .system_mut()
        .db()
        .faces()
        .find(|face| face.post_script_name == "HankenGrotesk-SemiBold")
        .map(|face| face.id)
        .expect("the SemiBold face");
    for (height, face) in [
        (18.0, regular),
        (24.2, regular),
        (24.3, semi_bold),
        (64.0, semi_bold),
    ] {
        let tree = tree_of(vec![
            layer(LayerProps::default()),
            child(
                1,
                ElementProps::Text(TextProps {
                    content: "Ho".to_owned(),
                    font: None,
                    size: TextSize::Height(height),
                    color: UiColor::hex(0xF2EEE6),
                    outline: None,
                    emissive: 1.0,
                }),
            ),
        ]);
        let mut layout = UiLayout::default();
        layout.update(&tree, &UiViewport::default(), &mut fonts);
        let buffer = layout.text(ElementId(2)).expect("the text has a layout");
        assert!(
            glyph_faces(buffer).iter().all(|&id| id == face),
            "a letter height of {height} uses another face"
        );
    }
}
