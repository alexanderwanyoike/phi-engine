//! Screenshot cases of large flat quads near the camera. Basic must draw them as Full does.

use std::path::Path;

use image::RgbaImage;

use super::{compare_basic, compare_cases, particle_scene};

fn is_red(pixel: [u8; 4]) -> bool {
    pixel[0] > 120 && pixel[2] < 70
}

fn is_blue(pixel: [u8; 4]) -> bool {
    pixel[2] > 120 && pixel[0] < 70
}

/// The pixels that pass `test` in both images, as a part of the pixels that pass it in one or
/// both.
fn overlap(a: &RgbaImage, b: &RgbaImage, test: fn([u8; 4]) -> bool) -> f32 {
    let (mut both, mut any) = (0, 0);
    for (a, b) in a.pixels().zip(b.pixels()) {
        let (a, b) = (test(a.0), test(b.0));
        both += usize::from(a && b);
        any += usize::from(a || b);
    }
    both as f32 / any.max(1) as f32
}

/// Gives a failure if Basic and the Full reference of the case show one of the colours at
/// different places.
fn covers_the_pixels_of_full(
    case: &str,
    basic: &RgbaImage,
    colors: &[fn([u8; 4]) -> bool],
) -> Option<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/references")
        .join(format!("full-{case}.png"));
    let full = image::open(path).expect("the Full reference").into_rgba8();
    let overlaps: Vec<f32> = colors
        .iter()
        .map(|&color| overlap(basic, &full, color))
        .collect();
    overlaps
        .iter()
        .any(|&part| part < 0.85)
        .then(|| format!("the overlap of each colour with Full is {overlaps:?}"))
}

fn any_look(_: &str, _: &RgbaImage) -> Option<String> {
    None
}

#[test]
fn particles_large_flat_ring() {
    compare_cases(
        &[(
            "particles-large-flat-ring",
            particle_scene::large_flat_ring(),
        )],
        any_look,
    );
}

#[test]
fn particles_large_flat_ring_on_basic() {
    compare_basic(
        &[(
            "particles-large-flat-ring",
            particle_scene::large_flat_ring(),
        )],
        |case, image| covers_the_pixels_of_full(case, image, &[is_blue]),
    );
}

#[test]
fn particles_flat_quad_at_near_plane() {
    compare_cases(
        &[(
            "particles-flat-quad-near-plane",
            particle_scene::flat_quad_at_near_plane(),
        )],
        any_look,
    );
}

#[test]
fn particles_flat_quad_at_near_plane_on_basic() {
    compare_basic(
        &[(
            "particles-flat-quad-near-plane",
            particle_scene::flat_quad_at_near_plane(),
        )],
        |case, image| covers_the_pixels_of_full(case, image, &[is_red, is_blue]),
    );
}
