//! Headless pictures of interface layers with and without bloom, on Full, Standard and Basic.

use std::path::Path;

use phi_core::{App, Vec2};
use phi_render::{GraphicsSettings, Msaa, RenderLevel};
use phi_scene::PostProcessSettings;
use phi_ui::{ElementProps, LayerProps, UiRect};

#[path = "support/ui_layer_scene.rs"]
mod ui_layer_scene;

use ui_layer_scene::{app, panel, rect, render, text, HEIGHT, WHITE, WIDTH};

/// The largest difference of a channel that the comparison with a reference accepts, because
/// GPU drivers can round a blend by one step.
const REFERENCE_TOLERANCE: u8 = 2;

const LEVELS: [RenderLevel; 3] = [RenderLevel::Full, RenderLevel::Standard, RenderLevel::Basic];

/// A layer 40 UI units from the top left corner.
fn layer(bloom: bool, order: i32) -> ElementProps {
    ElementProps::Layer(LayerProps {
        offset: Vec2::new(40.0, 40.0),
        order,
        bloom,
        ..LayerProps::default()
    })
}

/// A layer with a white "HH" at title size.
fn text_app(bloom: bool) -> App {
    app(vec![(None, layer(bloom, 0)), (Some(1), text(WHITE))])
}

/// Whether the pixel at this index is at most 12 pixels from `rect`.
fn near(rect: UiRect, index: usize) -> bool {
    let (x, y) = ((index as u32 % WIDTH) as f32, (index as u32 / WIDTH) as f32);
    x >= rect.x - 12.0
        && x < rect.x + rect.width + 12.0
        && y >= rect.y - 12.0
        && y < rect.y + rect.height + 12.0
}

/// The brightest green value of the picture with the bloom layer, at the pixels near the text
/// where the same text in a layer without bloom draws nothing, so outside its glyphs.
fn halo(level: RenderLevel) -> u8 {
    let [(normal, rect), (bloom, _)] = [false, true].map(|bloom| {
        let mut app = text_app(bloom);
        (render(&mut app, level), rect(&app, 2))
    });
    normal
        .as_chunks::<4>()
        .0
        .iter()
        .zip(bloom.as_chunks::<4>().0)
        .enumerate()
        .filter(|&(index, (normal, _))| near(rect, index) && normal[..3] == [0, 0, 0])
        .map(|(_, (_, bloom))| bloom[1])
        .max()
        .unwrap_or_default()
}

#[test]
fn white_text_in_a_bloom_layer_has_bloom_pixels_outside_its_glyphs_on_full() {
    let halo = halo(RenderLevel::Full);
    assert!(halo >= 16, "the halo of the bloom layer is {halo}");
}

#[test]
fn a_bloom_layer_draws_under_a_layer_without_bloom_with_a_lower_order_on_each_level() {
    for level in LEVELS {
        let mut app = app(vec![
            (None, layer(true, 1)),
            (Some(1), panel(0xFF0000)),
            (None, layer(false, 0)),
            (Some(3), panel(0x00FF00)),
        ]);
        let picture = render(&mut app, level);
        let panel = rect(&app, 4);
        let centre = (panel.y as u32 + 16) * WIDTH + panel.x as u32 + 16;
        let pixel = &picture[centre as usize * 4..][..3];
        assert!(
            pixel[0] < 32 && pixel[1] > 200,
            "{level:?} draws {pixel:?} where the panels are"
        );
    }
}

#[test]
fn white_text_in_a_bloom_layer_has_a_weaker_halo_on_standard_than_on_full() {
    let (full, standard) = (halo(RenderLevel::Full), halo(RenderLevel::Standard));
    assert!(
        (16..full).contains(&standard),
        "the halo is {full} on Full and {standard} on Standard"
    );
}

/// With bloom intensity 0, Standard has no bloom pass, so it draws the scene straight into the
/// output.
#[test]
fn a_text_edge_on_the_direct_standard_path_is_the_same_in_a_bloom_layer_and_a_normal_layer() {
    let [(normal, text), (bloom, _)] = [false, true].map(|bloom| {
        let mut app = text_app(bloom);
        app.world.insert_resource(PostProcessSettings {
            bloom_intensity: 0.0,
            ..PostProcessSettings::default()
        });
        (render(&mut app, RenderLevel::Standard), rect(&app, 2))
    });
    // White over black with half of the pixel covered, in sRGB.
    const HALF_COVER: i32 = 188;
    let edge = normal
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|&(index, _)| {
            let (x, y) = ((index as u32 % WIDTH) as f32, (index as u32 / WIDTH) as f32);
            x >= text.x && x < text.x + text.width && y >= text.y && y < text.y + text.height
        })
        .min_by_key(|(_, pixel)| (i32::from(pixel[1]) - HALF_COVER).abs())
        .map(|(index, _)| index * 4 + 1)
        .expect("a picture");
    assert!(
        normal[edge].abs_diff(HALF_COVER as u8) <= 8,
        "the text has no pixel at half cover"
    );
    assert!(
        normal[edge].abs_diff(bloom[edge]) <= 1,
        "the edge pixel is {} in a normal layer and {} in a bloom layer",
        normal[edge],
        bloom[edge]
    );
    let changed = normal
        .iter()
        .zip(&bloom)
        .filter(|(normal, bloom)| normal.abs_diff(**bloom) > 1)
        .count();
    assert_eq!(changed, 0, "{changed} channels differ");
}

#[test]
fn a_bloom_layer_keeps_the_same_pixels_at_both_sample_counts() {
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let [(plain, text), (smooth, _)] = [Msaa::Off, Msaa::X4].map(|msaa| {
            let mut app = text_app(true);
            app.world.resource_or_default::<GraphicsSettings>().msaa = msaa;
            (render(&mut app, level), rect(&app, 2))
        });
        // Multisampling changes the edges of the sprite and so its bloom, far from the text.
        let near_text = |picture: &[u8]| -> Vec<[u8; 4]> {
            let pixels = picture.as_chunks::<4>().0.iter().enumerate();
            pixels
                .filter(|&(index, _)| near(text, index))
                .map(|(_, pixel)| *pixel)
                .collect()
        };
        let plain = near_text(&plain);
        assert!(
            plain.iter().any(|pixel| pixel[1] > 200),
            "{level:?} draws no text"
        );
        assert!(plain == near_text(&smooth), "{level:?} bloom layer");
    }
}

/// The references come from the interface pass before bloom layers existed.
#[test]
fn an_interface_with_no_bloom_layer_keeps_the_capture_of_today() {
    let mut app = app(vec![
        (None, ElementProps::Layer(LayerProps::default())),
        (Some(1), panel(0x203040)),
        (Some(2), text(WHITE)),
    ]);
    let references = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/references");
    let mut failures = Vec::new();
    for level in LEVELS {
        let pixels = render(&mut app, level);
        let file = format!(
            "{}-ui-no-bloom-layer.png",
            format!("{level:?}").to_lowercase()
        );
        if let Some(dir) = std::env::var_os("PHI_UI_LAYER_SCREENSHOT_DIR") {
            image::RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone())
                .expect("RGBA image")
                .save(Path::new(&dir).join(&file))
                .expect("save the capture");
        }
        let reference = image::open(references.join(&file))
            .unwrap_or_else(|error| panic!("{file}: {error}"))
            .into_rgba8();
        let changed = pixels
            .iter()
            .zip(reference.as_raw())
            .filter(|(got, want)| got.abs_diff(**want) > REFERENCE_TOLERANCE)
            .count();
        if changed > 0 {
            failures.push(format!("{file}: {changed} channels differ"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
