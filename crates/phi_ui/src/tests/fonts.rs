use cosmic_text::skrifa::prelude::{FontRef, LocationRef, MetadataProvider, Size};

use crate::fonts::REGULAR;
use cosmic_text::{Attrs, Buffer, Family, FontSystem, Metrics, Shaping};

use crate::{FaceStyle, FontPath, SizeToken, TextProps, TextSize, UiColor, UiFonts, UiViewport};

/// Exo 2 (SIL OFL 1.1), a variable font with a default weight of 400.
const EXO_2: &[u8] = include_bytes!("../../tests/fonts/Exo2-Variable.ttf");

/// The height in pixels of the outline of the letter H at this font size.
fn h_height(font_size: f32) -> f32 {
    let face = FontRef::new(REGULAR).expect("the bundled font parses");
    let glyph = face.charmap().map('H').expect("the font has an H");
    let bounds = face
        .glyph_metrics(Size::unscaled(), LocationRef::default())
        .bounds(glyph)
        .expect("the H has an outline");
    let units_per_em = face
        .metrics(Size::unscaled(), LocationRef::default())
        .units_per_em;
    (bounds.y_max - bounds.y_min) * font_size / f32::from(units_per_em)
}

fn letter_height(size: SizeToken, viewport: UiViewport) -> f32 {
    h_height(
        UiFonts::default()
            .metrics(TextSize::Token(size), &viewport)
            .font_size,
    )
}

fn assert_height(got: f32, want: f32, what: &str) {
    assert!(
        (got - want).abs() < 0.01,
        "{what}: want letters {want} px high, got {got} px"
    );
}

#[test]
fn body_letters_are_18_pixels_high_at_1080p_and_36_at_4k() {
    let body = |width, height| letter_height(SizeToken::Body, UiViewport::new(width, height, 1.0));
    assert_height(body(1920, 1080), 18.0, "1080p");
    assert_height(body(3840, 2160), 36.0, "4K");
}

#[test]
fn heading_and_title_letters_are_larger_than_body_letters() {
    let viewport = UiViewport::default();
    assert_height(
        letter_height(SizeToken::Heading, viewport),
        18.0 * 1.35,
        "heading",
    );
    assert_height(
        letter_height(SizeToken::Title, viewport),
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
        letter_height(SizeToken::Body, viewport),
        36.0,
        "text scale 2",
    );
}

#[test]
fn a_project_file_that_is_not_a_font_gives_an_error_with_its_path() {
    let license = include_bytes!("../../fonts/OFL.txt");
    let Err(error) = UiFonts::with_fonts([("fonts/OFL.txt", license.as_slice())]) else {
        panic!("the license text was added as a font");
    };
    let message = error.to_string();
    assert!(message.contains("fonts/OFL.txt"), "no path in: {message}");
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

    let mut fonts =
        UiFonts::with_fonts([("fonts/Exo2-Variable.ttf", EXO_2)]).expect("the project font loads");
    assert_eq!(
        faces(&mut fonts),
        [
            "HankenGrotesk-Regular",
            "HankenGrotesk-SemiBold",
            "Exo2-Regular"
        ]
    );
}

/// A small test font with no cap height field and an H that is 640 units high, in 1000 units.
const CAP_FROM_H: &[u8] = include_bytes!("../../tests/fonts/CapFromH-Regular.ttf");

#[test]
fn the_faces_of_the_project_have_their_path_family_weight_and_cap_height() {
    let fonts = UiFonts::with_fonts([
        ("fonts/Exo2-Variable.ttf", EXO_2),
        ("fonts/CapFromH-Regular.ttf", CAP_FROM_H),
    ])
    .expect("the project fonts load");
    let faces: Vec<_> = fonts
        .faces()
        .iter()
        .map(|face| {
            (
                face.path.as_str(),
                face.family.as_str(),
                face.weight,
                face.style,
                face.stretch.to_number(),
                face.cap_height,
            )
        })
        .collect();
    assert_eq!(
        faces,
        [
            (
                "fonts/Exo2-Variable.ttf",
                "Exo 2",
                400,
                FaceStyle::Normal,
                5,
                0.69
            ),
            (
                "fonts/CapFromH-Regular.ttf",
                "Cap From H",
                400,
                FaceStyle::Normal,
                5,
                0.64
            ),
        ]
    );
}

/// A font collection file with two faces that share the tables of `font`.
fn collection(font: &[u8]) -> Vec<u8> {
    const HEADER: usize = 20;
    let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
    let directory = 12 + 16 * tables;
    let shift = u32::try_from(HEADER + 2 * directory).unwrap();
    let mut file = Vec::new();
    file.extend_from_slice(b"ttcf");
    file.extend_from_slice(&0x0001_0000_u32.to_be_bytes());
    file.extend_from_slice(&2_u32.to_be_bytes());
    for face in 0..2 {
        let offset = u32::try_from(HEADER + face * directory).unwrap();
        file.extend_from_slice(&offset.to_be_bytes());
    }
    for _ in 0..2 {
        let start = file.len();
        file.extend_from_slice(&font[..directory]);
        for table in 0..tables {
            let at = start + 12 + 16 * table + 8;
            let old = u32::from_be_bytes(file[at..at + 4].try_into().unwrap());
            file[at..at + 4].copy_from_slice(&(old + shift).to_be_bytes());
        }
    }
    file.extend_from_slice(font);
    file
}

fn font_error(fonts: &[(&str, &[u8])]) -> String {
    match UiFonts::with_fonts(fonts.iter().copied()) {
        Ok(_) => panic!("the fonts loaded"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_font_file_with_more_than_one_face_is_an_error() {
    let fonts = collection(CAP_FROM_H);
    assert_eq!(
        font_error(&[("fonts/Pair.ttc", &fonts)]),
        "fonts/Pair.ttc has 2 faces. Phi needs one face for each font file. Use a TTF or OTF file \
         for each face."
    );
}

#[test]
fn two_font_files_with_the_same_face_are_an_error() {
    assert_eq!(
        font_error(&[
            ("fonts/Exo2-Regular.ttf", EXO_2),
            ("fonts/Exo2-Regular-Copy.ttf", EXO_2),
        ]),
        "fonts/Exo2-Regular-Copy.ttf has the same face as fonts/Exo2-Regular.ttf: Exo 2, weight \
         400, normal style, normal stretch."
    );
}

#[test]
fn a_font_file_with_a_face_of_the_engine_font_is_an_error() {
    let semi_bold = include_bytes!("../../fonts/HankenGrotesk-SemiBold.ttf");
    for (path, font, weight) in [
        ("fonts/HankenGrotesk-Regular.ttf", REGULAR, 400),
        ("fonts/Hanken-SemiBold.ttf", semi_bold.as_slice(), 600),
    ] {
        assert_eq!(
            font_error(&[(path, font)]),
            format!(
                "{path} has the same face as the engine font Hanken Grotesk, weight {weight}, \
                 normal style. Remove it from [ui] fonts."
            )
        );
    }
}

#[test]
fn a_face_with_no_cap_height_and_no_h_is_an_error() {
    let font = include_bytes!("../../tests/fonts/NoCapHeight-Regular.ttf");
    assert_eq!(
        font_error(&[("fonts/Glyphs.ttf", font)]),
        "fonts/Glyphs.ttf has no cap height and no glyph H, so Phi cannot size its text."
    );
}

#[test]
fn check_accepts_a_project_font_and_names_the_fonts_of_the_project_for_another_path() {
    let fonts = UiFonts::with_fonts([
        ("fonts/Exo2-Regular.ttf", EXO_2),
        ("fonts/CapFromH-Regular.ttf", CAP_FROM_H),
    ])
    .expect("the project fonts load");
    let restart = "Phi reads phi.toml at start, so restart the game after you add a font.";
    assert!(fonts
        .check(&FontPath::new("fonts/Exo2-Regular.ttf"))
        .is_ok());
    let error = |fonts: &UiFonts, path: &str| {
        fonts
            .check(&FontPath::new(path))
            .expect_err(path)
            .to_string()
    };
    assert_eq!(
        error(&fonts, "fonts/Exo2-Regulr.ttf"),
        format!(
            "phi.toml has no font fonts/Exo2-Regulr.ttf. It has fonts/Exo2-Regular.ttf, \
             fonts/CapFromH-Regular.ttf. Did you mean fonts/Exo2-Regular.ttf? {restart}"
        )
    );
    assert_eq!(
        error(&fonts, "fonts/Bangers-Regular.ttf"),
        format!(
            "phi.toml has no font fonts/Bangers-Regular.ttf. It has fonts/Exo2-Regular.ttf, \
             fonts/CapFromH-Regular.ttf. {restart}"
        )
    );
    assert_eq!(
        error(&UiFonts::new(), "fonts/Exo2-Regular.ttf"),
        format!(
            "phi.toml has no font fonts/Exo2-Regular.ttf. Its [ui] fonts list is empty. {restart}"
        )
    );
}

const FALLBACK_ONE: &[u8] = include_bytes!("../../tests/fonts/FallbackOne-Regular.ttf");
const FALLBACK_TWO: &[u8] = include_bytes!("../../tests/fonts/FallbackTwo-Regular.ttf");
const FALLBACK_BOLD: &[u8] = include_bytes!("../../tests/fonts/FallbackBold-Bold.ttf");

/// The family of the face that draws each glyph of a body text in these fonts.
fn drawn_families(fonts: &[(&str, &[u8])], content: &str) -> Vec<String> {
    let mut fonts = UiFonts::with_fonts(fonts.iter().copied()).expect("the fonts load");
    let text = TextProps {
        font: None,
        content: content.to_owned(),
        size: TextSize::Token(SizeToken::Body),
        color: UiColor::hex(0xffffff),
    };
    let mut buffer = fonts.text_buffer(&text, &UiViewport::default());
    shaped_families(fonts.system_mut(), &mut buffer)
}

/// Shapes the buffer, and gives the family of the face of each glyph.
fn shaped_families(system: &mut FontSystem, buffer: &mut Buffer) -> Vec<String> {
    buffer.shape_until_scroll(system, false);
    buffer
        .layout_runs()
        .flat_map(|run| run.glyphs.iter().map(|glyph| glyph.font_id))
        .map(|id| system.db().face(id).unwrap().families[0].0.clone())
        .collect()
}

#[test]
fn a_letter_that_the_engine_font_does_not_have_comes_from_the_project_face_of_the_nearest_weight() {
    let fonts = [
        ("fonts/FallbackBold-Bold.ttf", FALLBACK_BOLD),
        ("fonts/FallbackOne-Regular.ttf", FALLBACK_ONE),
    ];
    assert_eq!(
        drawn_families(&fonts, "H\u{416}"),
        ["Hanken Grotesk", "Fallback One"]
    );
}

#[test]
fn of_two_project_faces_with_the_same_weight_the_first_in_phi_toml_gives_a_missing_letter() {
    let one = ("fonts/FallbackOne-Regular.ttf", FALLBACK_ONE);
    let two = ("fonts/FallbackTwo-Regular.ttf", FALLBACK_TWO);
    assert_eq!(drawn_families(&[one, two], "\u{416}"), ["Fallback One"]);
    assert_eq!(drawn_families(&[two, one], "\u{416}"), ["Fallback Two"]);
}

#[test]
fn a_letter_that_a_project_face_does_not_have_comes_from_the_engine_font_first() {
    let mut fonts = UiFonts::with_fonts([
        ("fonts/Exo2-Regular.ttf", EXO_2),
        ("fonts/FallbackOne-Regular.ttf", FALLBACK_ONE),
    ])
    .expect("the fonts load");
    let system = fonts.system_mut();
    let mut buffer = Buffer::new(system, Metrics::new(20.0, 24.0));
    let exo = Attrs::new().family(Family::Name("Exo 2"));
    // Exo 2 has no Greek, and Hanken Grotesk has it.
    buffer.set_text("A\u{3b1}", &exo, Shaping::Advanced, None);
    assert_eq!(
        shaped_families(system, &mut buffer),
        ["Exo 2", "Hanken Grotesk"]
    );
}

#[test]
fn the_engine_font_gives_a_missing_letter_before_a_nearer_face_or_a_system_fallback_family() {
    let noto = include_bytes!("../../tests/fonts/NotoSans-Italic.ttf");
    let mut fonts = UiFonts::with_fonts([
        ("fonts/Exo2-Regular.ttf", EXO_2),
        ("fonts/NotoSans-Italic.ttf", noto),
    ])
    .expect("the fonts load");
    let system = fonts.system_mut();
    let mut buffer = Buffer::new(system, Metrics::new(20.0, 24.0));
    // The italic face of the family "Noto Sans" is the nearest face to an italic text, and the
    // first family of the Linux fallback of cosmic-text.
    let exo = Attrs::new()
        .family(Family::Name("Exo 2"))
        .style(cosmic_text::Style::Italic);
    buffer.set_text("A\u{3b1}", &exo, Shaping::Advanced, None);
    assert_eq!(
        shaped_families(system, &mut buffer),
        ["Exo 2", "Hanken Grotesk"]
    );
}
