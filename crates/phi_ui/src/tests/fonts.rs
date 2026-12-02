use std::path::PathBuf;

use cosmic_text::ttf_parser::Face;

use crate::{TextSize, UiFonts, UiViewport};

const REGULAR: &[u8] = include_bytes!("../../fonts/HankenGrotesk-Regular.ttf");

/// The height in pixels of the outline of the letter H at this font size.
fn h_height(font_size: f32) -> f32 {
    let face = Face::parse(REGULAR, 0).expect("the bundled font parses");
    let glyph = face.glyph_index('H').expect("the font has an H");
    let bounds = face
        .glyph_bounding_box(glyph)
        .expect("the H has an outline");
    f32::from(bounds.y_max - bounds.y_min) * font_size / f32::from(face.units_per_em())
}

fn letter_height(size: TextSize, viewport: UiViewport) -> f32 {
    h_height(UiFonts::default().metrics(size, &viewport).font_size)
}

fn assert_height(got: f32, want: f32, what: &str) {
    assert!(
        (got - want).abs() < 0.01,
        "{what}: want letters {want} px high, got {got} px"
    );
}

#[test]
fn body_letters_are_18_pixels_high_at_1080p_and_36_at_4k() {
    let body = |width, height| letter_height(TextSize::Body, UiViewport::new(width, height, 1.0));
    assert_height(body(1920, 1080), 18.0, "1080p");
    assert_height(body(3840, 2160), 36.0, "4K");
}

#[test]
fn heading_and_title_letters_are_larger_than_body_letters() {
    let viewport = UiViewport::default();
    assert_height(
        letter_height(TextSize::Heading, viewport),
        18.0 * 1.35,
        "heading",
    );
    assert_height(
        letter_height(TextSize::Title, viewport),
        18.0 * 1.8,
        "title",
    );
}

#[test]
fn the_text_scale_of_the_player_makes_letters_larger() {
    let viewport = UiViewport {
        text_scale: 2.0,
        ..UiViewport::default()
    };
    assert_height(
        letter_height(TextSize::Body, viewport),
        36.0,
        "text scale 2",
    );
}

#[test]
fn a_project_file_that_is_not_a_font_gives_an_error_with_its_path() {
    let license = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/fonts/OFL.txt"));
    let Err(error) = UiFonts::with_files(std::slice::from_ref(&license)) else {
        panic!("the license text was added as a font");
    };
    let message = error.to_string();
    assert!(
        message.contains(&license.display().to_string()),
        "no path in: {message}"
    );
}

#[test]
fn the_interface_has_only_the_bundled_fonts_and_the_fonts_of_the_project() {
    let faces = |fonts: &mut UiFonts| -> Vec<String> {
        fonts
            .system_mut()
            .db()
            .faces()
            .map(|face| face.post_script_name.clone())
            .collect()
    };
    assert_eq!(
        faces(&mut UiFonts::new()),
        ["HankenGrotesk-Regular", "HankenGrotesk-SemiBold"]
    );

    let project_font = PathBuf::from(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/fonts/HankenGrotesk-SemiBold.ttf"
    ));
    let mut fonts = UiFonts::with_files(&[project_font]).expect("the project font loads");
    assert_eq!(faces(&mut fonts).len(), 3);
}
