//! Screenshot cases of flipbooks, pixelated images, streaks and flat quads.

use std::ops::Range;

use image::RgbaImage;

use super::{compare_basic, compare_cases, particle_scene, pixels_in, HEIGHT, WIDTH};

const LEFT: Range<u32> = 0..WIDTH / 2;
const RIGHT: Range<u32> = WIDTH / 2..WIDTH;

fn warm(pixel: [u8; 4]) -> bool {
    i32::from(pixel[0]) > i32::from(pixel[2]) + 60 && pixel[0] > 80
}

fn cool(pixel: [u8; 4]) -> bool {
    i32::from(pixel[2]) > i32::from(pixel[0]) + 60 && pixel[2] > 80
}

/// The mean row of the pixels in `columns` that pass `test`, and their count.
fn mean_row(image: &RgbaImage, columns: &Range<u32>, test: fn([u8; 4]) -> bool) -> (f32, usize) {
    let rows: Vec<u32> = image
        .enumerate_pixels()
        .filter(|(x, _, pixel)| columns.contains(x) && test(pixel.0))
        .map(|(_, y, _)| y)
        .collect();
    let sum: u32 = rows.iter().sum();
    (sum as f32 / rows.len().max(1) as f32, rows.len())
}

/// The young puffs at the bottom of the column show warm frames, and the old puffs at the top
/// show cool frames. With no flipbook, each puff shows all frames, warm over cool.
fn smoke_plays_flipbook(image: &RgbaImage, columns: Range<u32>) -> Option<String> {
    let (warm_row, warm) = mean_row(image, &columns, warm);
    let (cool_row, cool) = mean_row(image, &columns, cool);
    if warm < 30 || cool < 30 {
        return Some(format!("the smoke has {warm} warm and {cool} cool pixels"));
    }
    (warm_row < cool_row + 10.0).then(|| {
        format!(
            "the warm frames (mean row {warm_row:.0}) are not below the cool frames (mean row \
             {cool_row:.0})"
        )
    })
}

/// A pixelated checker of 2 by 2 texels has hard texel edges, so few of its pixels mix red
/// and blue. A smooth filter mixes them over half the particle.
fn checker_is_pixelated(image: &RgbaImage, columns: Range<u32>) -> Option<String> {
    let area = (columns, 0..HEIGHT);
    let red = pixels_in(image, area.clone(), |p| p[0] > 120 && p[2] < 50);
    let blue = pixels_in(image, area.clone(), |p| p[2] > 120 && p[0] < 50);
    // Purple, so that the grey floor does not count.
    let mixed = pixels_in(image, area, |p| p[0] >= 90 && p[2] >= 90 && p[1] < 40);
    if red < 200 || blue < 200 {
        return Some(format!("the checker has {red} red and {blue} blue pixels"));
    }
    (mixed * 5 > red + blue).then(|| {
        format!("the checker mixes red and blue in {mixed} pixels, with {red} red and {blue} blue")
    })
}

/// The longest run of bright pixels in one row of `columns`.
fn longest_bright_run(image: &RgbaImage, columns: &Range<u32>) -> u32 {
    (0..HEIGHT)
        .map(|y| {
            columns
                .clone()
                .fold((0, 0), |(run, longest), x| {
                    if image.get_pixel(x, y).0[..3].iter().any(|&c| c > 200) {
                        (run + 1, longest.max(run + 1))
                    } else {
                        (0, longest)
                    }
                })
                .1
        })
        .max()
        .unwrap_or(0)
}

/// Sparks that move along +x stretch into long streaks. Billboards of their size are a few
/// pixels wide.
fn streaks_stretch(image: &RgbaImage, columns: Range<u32>) -> Option<String> {
    let run = longest_bright_run(image, &columns);
    (run < 12).then(|| format!("the longest streak is {run} pixels"))
}

/// A flat ring on the floor is much wider than tall. A billboard ring is round. The bloom
/// around the ring is dark blue, so it does not count.
fn ring_lies_flat(image: &RgbaImage, columns: Range<u32>) -> Option<String> {
    let cyan: Vec<(u32, u32)> = image
        .enumerate_pixels()
        .filter(|(x, _, pixel)| {
            columns.contains(x) && pixel.0[1] > 150 && pixel.0[2] > 200 && pixel.0[0] < 120
        })
        .map(|(x, y, _)| (x, y))
        .collect();
    let width = cyan.iter().map(|p| p.0).max()? - cyan.iter().map(|p| p.0).min()? + 1;
    let height = cyan.iter().map(|p| p.1).max()? - cyan.iter().map(|p| p.1).min()? + 1;
    (width < height * 2).then(|| format!("the ring is {width} by {height} pixels"))
}

fn smoke_and_checker(_: &str, image: &RgbaImage) -> Option<String> {
    smoke_plays_flipbook(image, LEFT).or_else(|| checker_is_pixelated(image, RIGHT))
}

fn streaks_and_flat_ring(_: &str, image: &RgbaImage) -> Option<String> {
    streaks_stretch(image, LEFT).or_else(|| ring_lies_flat(image, RIGHT))
}

fn streaks_and_smoke_2d(_: &str, image: &RgbaImage) -> Option<String> {
    streaks_stretch(image, LEFT).or_else(|| smoke_plays_flipbook(image, RIGHT))
}

#[test]
fn particles_flipbook_smoke() {
    compare_cases(
        &[("particles-flipbook-smoke", particle_scene::flipbook_smoke())],
        smoke_and_checker,
    );
}

#[test]
fn particles_flipbook_smoke_on_basic() {
    compare_basic(
        &[("particles-flipbook-smoke", particle_scene::flipbook_smoke())],
        smoke_and_checker,
    );
}

#[test]
fn particles_velocity_streaks() {
    compare_cases(
        &[(
            "particles-velocity-streaks",
            particle_scene::velocity_streaks(),
        )],
        streaks_and_flat_ring,
    );
}

#[test]
fn particles_velocity_streaks_on_basic() {
    compare_basic(
        &[(
            "particles-velocity-streaks",
            particle_scene::velocity_streaks(),
        )],
        streaks_and_flat_ring,
    );
}

#[test]
fn particles_2d_flipbook_and_streaks() {
    compare_cases(
        &[(
            "particles-2d-flipbook-streaks",
            particle_scene::flipbook_and_streaks_2d(),
        )],
        streaks_and_smoke_2d,
    );
}

#[test]
fn particles_2d_flipbook_and_streaks_on_basic() {
    compare_basic(
        &[(
            "particles-2d-flipbook-streaks",
            particle_scene::flipbook_and_streaks_2d(),
        )],
        streaks_and_smoke_2d,
    );
}

/// The decayed spark draws as a round dot.
fn decayed_dot(_: &str, image: &RgbaImage) -> Option<String> {
    let bright = pixels_in(image, (0..WIDTH, 0..HEIGHT), |p| {
        p[..3].iter().any(|&c| c > 200)
    });
    (bright < 20).then(|| format!("the decayed spark has {bright} bright pixels"))
}

#[test]
fn particles_decayed_streak() {
    compare_cases(
        &[("particles-decayed-streak", particle_scene::decayed_streak())],
        decayed_dot,
    );
}

#[test]
fn particles_decayed_streak_on_basic() {
    compare_basic(
        &[("particles-decayed-streak", particle_scene::decayed_streak())],
        decayed_dot,
    );
}

fn is_cell_color(pixel: [u8; 4], color: [u8; 3]) -> bool {
    color
        .iter()
        .zip(pixel)
        .all(|(&want, got)| if want > 0 { got > 150 } else { got < 80 })
}

/// Each particle shows the colour of its own cell at its centre, and no pixel of a particle
/// shows another cell. The 2D camera shows 3 units above and below its centre.
fn each_cell_shows(_: &str, image: &RgbaImage) -> Option<String> {
    let pixels_per_unit = HEIGHT as f32 / 6.0;
    let colors = particle_scene::CELL_COLORS;
    let wrong: Vec<String> = colors
        .iter()
        .enumerate()
        .filter_map(|(frame, &color)| {
            let x = WIDTH as f32 / 2.0 + particle_scene::cell_x(frame) * pixels_per_unit;
            let centre = image.get_pixel(x as u32, HEIGHT / 2).0;
            if !is_cell_color(centre, color) {
                return Some(format!("frame {frame} shows {centre:?}"));
            }
            // The particle is 1.2 units wide.
            let half = (0.6 * pixels_per_unit).ceil() as u32 + 1;
            let area = (
                x as u32 - half..x as u32 + half,
                HEIGHT / 2 - half..HEIGHT / 2 + half,
            );
            let foreign = pixels_in(image, area, |pixel| {
                colors
                    .iter()
                    .any(|&other| other != color && is_cell_color(pixel, other))
            });
            (foreign > 0).then(|| format!("frame {frame} shows {foreign} pixels of other cells"))
        })
        .collect();
    (!wrong.is_empty()).then(|| wrong.join(", "))
}

#[test]
fn particles_2d_flipbook_cells() {
    compare_cases(
        &[(
            "particles-2d-flipbook-cells",
            particle_scene::flipbook_cells(),
        )],
        each_cell_shows,
    );
}

#[test]
fn particles_2d_flipbook_cells_on_basic() {
    compare_basic(
        &[(
            "particles-2d-flipbook-cells",
            particle_scene::flipbook_cells(),
        )],
        each_cell_shows,
    );
}
