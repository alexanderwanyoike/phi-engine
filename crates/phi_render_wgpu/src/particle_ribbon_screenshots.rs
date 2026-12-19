//! Screenshot cases of ribbons behind moving entities, in 3D, in 2D and in texture views.

use std::ops::Range;

use image::RgbaImage;

use super::{compare_basic, compare_cases, ribbon_scene, HEIGHT, WIDTH};

const LEFT: Range<u32> = 0..WIDTH / 2;
const RIGHT: Range<u32> = WIDTH / 2..WIDTH;

/// Smaller groups are edge pixels of the anti-aliasing.
const MIN_GROUP: usize = 6;

/// The sizes of the groups of touching pixels (8 neighbours) in `columns` that pass `test`,
/// largest first, without the groups smaller than `MIN_GROUP`.
fn groups(image: &RgbaImage, columns: Range<u32>, test: fn([u8; 4]) -> bool) -> Vec<usize> {
    let lit = |x: u32, y: u32| columns.contains(&x) && y < HEIGHT && test(image.get_pixel(x, y).0);
    let mut seen = vec![false; (WIDTH * HEIGHT) as usize];
    let mut sizes = Vec::new();
    for start in (0..HEIGHT).flat_map(|y| columns.clone().map(move |x| (x, y))) {
        if seen[(start.1 * WIDTH + start.0) as usize] || !lit(start.0, start.1) {
            continue;
        }
        let mut size = 0;
        let mut stack = vec![start];
        seen[(start.1 * WIDTH + start.0) as usize] = true;
        while let Some((x, y)) = stack.pop() {
            size += 1;
            for (nx, ny) in (-1..=1)
                .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                .filter_map(|(dx, dy)| Some((x.checked_add_signed(dx)?, y.checked_add_signed(dy)?)))
            {
                if lit(nx, ny) && !seen[(ny * WIDTH + nx) as usize] {
                    seen[(ny * WIDTH + nx) as usize] = true;
                    stack.push((nx, ny));
                }
            }
        }
        if size >= MIN_GROUP {
            sizes.push(size);
        }
    }
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    sizes
}

/// The ribbon in `columns` is one band with no gap, also at its corners.
fn one_band(
    image: &RgbaImage,
    name: &str,
    columns: Range<u32>,
    test: fn([u8; 4]) -> bool,
    min: usize,
) -> Option<String> {
    let sizes = groups(image, columns, test);
    (sizes.len() != 1 || sizes[0] < min)
        .then(|| format!("the {name} ribbon is not one band: groups {sizes:?}"))
}

fn checker(p: [u8; 4]) -> bool {
    p[0].max(p[2]) > 140 && p[1] < 100
}

fn cyan(p: [u8; 4]) -> bool {
    p[2] > 200 && p[2] > p[0].saturating_add(50)
}

fn orange(p: [u8; 4]) -> bool {
    p[0] > 180 && p[2] < 100
}

fn checker_ribbon(_: &str, image: &RgbaImage) -> Option<String> {
    one_band(image, "checker", LEFT, checker, 150)
}

fn orange_ribbon(_: &str, image: &RgbaImage) -> Option<String> {
    one_band(image, "orange", LEFT, orange, 300)
}

fn texture_view_ribbon(image: &RgbaImage) -> Option<String> {
    one_band(image, "texture view", RIGHT, cyan, 60)
}

/// Basic draws no texture views, so only the GPU levels check the right half.
fn ribbons_3d(case: &str, image: &RgbaImage) -> Option<String> {
    checker_ribbon(case, image).or_else(|| texture_view_ribbon(image))
}

fn ribbons_2d(case: &str, image: &RgbaImage) -> Option<String> {
    orange_ribbon(case, image).or_else(|| texture_view_ribbon(image))
}

#[test]
fn particles_ribbon() {
    compare_cases(
        &[("particles-ribbon", ribbon_scene::ribbons_3d())],
        ribbons_3d,
    );
}

#[test]
fn particles_ribbon_on_basic() {
    compare_basic(
        &[("particles-ribbon", ribbon_scene::ribbons_3d())],
        checker_ribbon,
    );
}

#[test]
fn particles_2d_ribbon() {
    compare_cases(
        &[("particles-2d-ribbon", ribbon_scene::ribbons_2d())],
        ribbons_2d,
    );
}

#[test]
fn particles_2d_ribbon_on_basic() {
    compare_basic(
        &[("particles-2d-ribbon", ribbon_scene::ribbons_2d())],
        orange_ribbon,
    );
}
