use image::RgbaImage;
use phi_render::{FrameDesc, Msaa, RenderLevel};

use phi_render_cpu::CpuRenderer;

use super::{compare, screenshot_gpu, HeadlessRenderer, HEIGHT, WIDTH};

#[path = "../tests/support/particle_scene.rs"]
mod particle_scene;

#[path = "particle_look_screenshots.rs"]
mod particle_look_screenshots;

#[path = "../tests/support/ribbon_scene.rs"]
mod ribbon_scene;

#[path = "particle_perspective_screenshots.rs"]
mod particle_perspective_screenshots;

#[path = "particle_ribbon_screenshots.rs"]
mod particle_ribbon_screenshots;

#[path = "particle_soft_screenshots.rs"]
mod particle_soft_screenshots;

/// Compares each case with its references on Full and Standard, with four-sample MSAA and with
/// FXAA. `check` also gets each image, for the parts of a case that a reference cannot show
/// clearly.
fn compare_cases(cases: &[(&str, FrameDesc)], check: impl Fn(&str, &RgbaImage) -> Option<String>) {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut failures = Vec::new();
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        for (case, frame) in cases {
            for msaa in [Msaa::X4, Msaa::Off] {
                if msaa == Msaa::X4 && !renderer.caps().msaa4_available {
                    continue;
                }
                let mut frame = frame.clone();
                frame.graphics.msaa = msaa;
                frame.graphics.fxaa = msaa == Msaa::Off;
                let pixels = renderer.render_to_rgba8(&frame, None).expect("draw frame");
                let reference = match msaa {
                    Msaa::X4 => (*case).to_owned(),
                    Msaa::Off => format!("{case}-fxaa"),
                };
                let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone()).unwrap();
                if let Some(failure) = check(case, &image) {
                    failures.push(format!("{name}-{reference}: {failure}"));
                }
                compare(name, &reference, pixels, &mut failures);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Compares each case with its Basic reference. Basic needs no GPU, so these checks run on
/// each host.
fn compare_basic(cases: &[(&str, FrameDesc)], check: impl Fn(&str, &RgbaImage) -> Option<String>) {
    let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).expect("Basic renderer");
    let mut failures = Vec::new();
    for (case, frame) in cases {
        renderer.render(frame, None).expect("draw Basic");
        let pixels = renderer.rgba().to_vec();
        let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone()).unwrap();
        if let Some(failure) = check(case, &image) {
            failures.push(format!("basic-{case}: {failure}"));
        }
        compare("basic", case, pixels, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The number of pixels in the given columns whose brightest channel is above 200.
fn bright_pixels(image: &RgbaImage, columns: std::ops::Range<u32>) -> usize {
    image
        .enumerate_pixels()
        .filter(|(x, _, pixel)| columns.contains(x) && pixel.0[..3].iter().any(|&c| c > 200))
        .count()
}

#[test]
fn particles_additive_ring_sparks() {
    compare_cases(
        &[("particles-ring", particle_scene::ring_sparks())],
        bright_rings,
    );
}

#[test]
fn particles_additive_ring_sparks_on_basic() {
    compare_basic(
        &[("particles-ring", particle_scene::ring_sparks())],
        bright_rings,
    );
}

fn bright_rings(_: &str, image: &RgbaImage) -> Option<String> {
    let (shapes, images) = (
        bright_pixels(image, 0..WIDTH / 2),
        bright_pixels(image, WIDTH / 2..WIDTH),
    );
    (shapes < 100 || images < 100)
        .then(|| format!("the rings have too few bright pixels: shapes {shapes}, images {images}"))
}

/// The number of bright cyan pixels in the given columns.
fn cyan_pixels(image: &RgbaImage, columns: std::ops::Range<u32>) -> usize {
    image
        .enumerate_pixels()
        .filter(|(x, _, pixel)| columns.contains(x) && pixel.0[2] > 200 && pixel.0[0] < 120)
        .count()
}

/// The right edge of the wall is near column 175 in the image. Bloom can make a few pixels
/// next to the edge cyan, so the wall check stops before it.
#[test]
fn particles_hide_behind_an_opaque_wall_and_show_in_front_of_it() {
    compare_cases(
        &[("particles-wall", particle_scene::wall_sparks())],
        wall_hides_sparks,
    );
}

#[test]
fn particles_hide_behind_an_opaque_wall_on_basic() {
    compare_basic(
        &[("particles-wall", particle_scene::wall_sparks())],
        wall_hides_sparks,
    );
}

fn wall_hides_sparks(_: &str, image: &RgbaImage) -> Option<String> {
    let hidden = cyan_pixels(image, 0..166);
    let past_the_edge = cyan_pixels(image, 176..WIDTH);
    let front = bright_pixels(image, 0..172);
    (hidden > 0 || past_the_edge < 10 || front < 50).then(|| {
        format!(
            "cyan pixels: {hidden} on the wall and {past_the_edge} past its edge; \
             bright pixels in front: {front}"
        )
    })
}

/// The number of pixels in the given columns with the orange of the sparks and no blue of the
/// glass.
fn orange_pixels(image: &RgbaImage, columns: std::ops::Range<u32>) -> usize {
    image
        .enumerate_pixels()
        .filter(|(x, _, pixel)| columns.contains(x) && pixel.0[0] > 150 && pixel.0[2] < 90)
        .count()
}

/// The number of pixels in the given columns where orange sparks show through the blue glass.
fn tinted_pixels(image: &RgbaImage, columns: std::ops::Range<u32>) -> usize {
    image
        .enumerate_pixels()
        .filter(|(x, _, pixel)| columns.contains(x) && pixel.0[0] > 90 && pixel.0[2] > 120)
        .count()
}

#[test]
fn particles_alpha_behind_glass() {
    compare_cases(
        &[("particles-glass", particle_scene::glass_sparks())],
        |_, image| {
            let left = 0..WIDTH / 2;
            let (over_glass, through_glass, in_front) = (
                orange_pixels(image, left.clone()),
                tinted_pixels(image, left),
                orange_pixels(image, WIDTH / 2..WIDTH),
            );
            (over_glass > 0 || through_glass < 20 || in_front < 50).then(|| {
                format!(
                    "behind the glass: {over_glass} orange and {through_glass} tinted pixels; \
                     in front of it: {in_front} orange pixels"
                )
            })
        },
    );
}

/// Basic draws blend meshes as opaque, so the sparks behind the glass do not show there. The
/// alpha sparks in front of the glass must show.
#[test]
fn particles_alpha_in_front_of_glass_on_basic() {
    compare_basic(
        &[("particles-glass", particle_scene::glass_sparks())],
        |_, image| {
            let left = 0..WIDTH / 2;
            let (behind, in_front) = (
                orange_pixels(image, left.clone()) + tinted_pixels(image, left),
                orange_pixels(image, WIDTH / 2..WIDTH),
            );
            (behind > 0 || in_front < 50).then(|| {
                format!("{behind} pixels of sparks behind the glass; {in_front} orange in front")
            })
        },
    );
}

/// Columns inside the square, away from its soft edge.
const SQUARE_COLUMNS: std::ops::Range<u32> = 100..156;
/// The pixels inside the two quads of `new_over_old` at the top right.
const NEW_OVER_OLD: (std::ops::Range<u32>, std::ops::Range<u32>) = (206..222, 22..36);

#[test]
fn particles_2d_bursts_among_sprites() {
    compare_cases(
        &[("particles-2d-sprites", particle_scene::sprite_sparks())],
        bursts_among_sprites,
    );
}

#[test]
fn particles_2d_bursts_among_sprites_on_basic() {
    compare_basic(
        &[("particles-2d-sprites", particle_scene::sprite_sparks())],
        bursts_among_sprites,
    );
}

fn bursts_among_sprites(_: &str, image: &RgbaImage) -> Option<String> {
    let behind_on_square = orange_pixels(image, SQUARE_COLUMNS);
    let behind_beside = orange_pixels(image, 0..SQUARE_COLUMNS.start);
    let front_on_square = cyan_pixels(image, SQUARE_COLUMNS);
    let new = pixels_in(image, NEW_OVER_OLD, |[r, g, ..]| g > r + 60);
    let old = pixels_in(image, NEW_OVER_OLD, |[r, g, ..]| r > g);
    (behind_on_square > 0 || behind_beside < 10 || front_on_square < 20 || new < 150 || old > 0)
        .then(|| {
            format!(
                "orange: {behind_on_square} on the square and {behind_beside} beside \
                 it; cyan on the square: {front_on_square}; new over old: {new} new \
                 and {old} old pixels"
            )
        })
}

/// The main view shows the texture of the texture camera on a screen. The texture has the
/// portal sparks and not the sparks of the default layer.
#[test]
fn particles_in_3d_texture_view() {
    compare_cases(
        &[(
            "particles-texture-view",
            particle_scene::texture_view_sparks(),
        )],
        |_, image| {
            let (portal, default) = (cyan_pixels(image, 0..WIDTH), orange_pixels(image, 0..WIDTH));
            (portal < 30 || default > 0)
                .then(|| format!("the screen has {portal} cyan pixels and {default} orange pixels"))
        },
    );
}

#[test]
fn particles_in_2d_texture_view() {
    compare_cases(
        &[(
            "particles-2d-texture-view",
            particle_scene::texture_view_2d_sparks(),
        )],
        |_, image| {
            let (portal, default) = (cyan_pixels(image, 0..WIDTH), orange_pixels(image, 0..WIDTH));
            (portal < 30 || default > 0)
                .then(|| format!("the screen has {portal} cyan pixels and {default} orange pixels"))
        },
    );
}

/// The far sparks are in the rows above `FAR_ROWS_END`, and the near sparks below it.
const FAR_ROWS_END: u32 = 50;

/// The number of pixels in the given columns and rows that pass `test`.
fn pixels_in(
    image: &RgbaImage,
    (columns, rows): (std::ops::Range<u32>, std::ops::Range<u32>),
    test: impl Fn([u8; 4]) -> bool,
) -> usize {
    image
        .enumerate_pixels()
        .filter(|(x, y, pixel)| columns.contains(x) && rows.contains(y) && test(pixel.0))
        .count()
}

/// The 8-bit sRGB channels of a linear colour.
fn srgb8(color: phi_core::Color) -> [u8; 3] {
    [color.r, color.g, color.b].map(|linear| {
        let srgb = if linear <= 0.003_130_8 {
            linear * 12.92
        } else {
            1.055 * linear.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round() as u8
    })
}

/// In dense fog, far alpha sparks take the fog colour and far additive sparks fade to 0. The
/// near sparks keep most of their colour.
#[test]
fn particles_fade_into_fog() {
    compare_cases(
        &[("particles-fog", particle_scene::fog_sparks())],
        sparks_fade_into_fog,
    );
}

#[test]
fn particles_fade_into_fog_on_basic() {
    compare_basic(
        &[("particles-fog", particle_scene::fog_sparks())],
        sparks_fade_into_fog,
    );
}

fn sparks_fade_into_fog(_: &str, image: &RgbaImage) -> Option<String> {
    let orange = |[r, _, b, _]: [u8; 4]| r > 150 && u16::from(r) > u16::from(b) + 80;
    // Standard tone maps the near cyan sparks over the fog to near white, so the
    // check asks only for a bright blue channel.
    let blue = |[_, _, b, _]: [u8; 4]| b > 200;
    // The alpha sparks are on the left and the additive sparks on the right. The far
    // alpha sparks take the grey fog colour, so only the right side has the far blue
    // check.
    let (left, right) = (0..WIDTH / 2, WIDTH / 2..WIDTH);
    let (far, near) = (0..FAR_ROWS_END, FAR_ROWS_END..HEIGHT);
    // The far alpha ring must also be there, in the fog colour on the sky.
    let fog = srgb8(particle_scene::FOG);
    let in_fog = |pixel: [u8; 4]| (0..3).all(|c| pixel[c].abs_diff(fog[c]) <= 40);
    let counts = [
        pixels_in(image, (0..WIDTH, far.clone()), orange),
        pixels_in(image, (right.clone(), far.clone()), blue),
        pixels_in(image, (left.clone(), far), in_fog),
        pixels_in(image, (left, near.clone()), orange),
        pixels_in(image, (right, near), blue),
    ];
    let [far_orange, far_blue, far_fog, near_orange, near_blue] = counts;
    let failed =
        far_orange > 0 || far_blue > 0 || far_fog < 20 || near_orange < 30 || near_blue < 30;
    failed.then(|| {
        format!(
            "far: {far_orange} orange, {far_blue} blue and {far_fog} fog pixels; \
             near: {near_orange} orange and {near_blue} blue pixels"
        )
    })
}

#[test]
fn a_camera_draws_only_the_particles_on_its_view_layers() {
    compare_cases(
        &[("particles-layers", particle_scene::layer_sparks())],
        only_default_layer,
    );
}

#[test]
fn a_camera_draws_only_the_particles_on_its_view_layers_on_basic() {
    compare_basic(
        &[("particles-layers", particle_scene::layer_sparks())],
        only_default_layer,
    );
}

fn only_default_layer(_: &str, image: &RgbaImage) -> Option<String> {
    let (portal, default) = (
        cyan_pixels(image, 0..WIDTH),
        bright_pixels(image, 0..WIDTH / 2),
    );
    (portal > 0 || default < 50)
        .then(|| format!("{portal} pixels of the portal layer and {default} of the default layer"))
}

#[test]
fn particles_draw_in_a_3d_scene_with_no_mesh() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut frame = particle_scene::ring_sparks();
    frame.meshes.clear();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        let pixels = renderer.render_to_rgba8(&frame, None).expect("draw frame");
        let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels).unwrap();
        let (shapes, images) = (
            bright_pixels(&image, 0..WIDTH / 2),
            bright_pixels(&image, WIDTH / 2..WIDTH),
        );
        assert!(
            shapes > 100 && images > 100,
            "{level:?}: shapes {shapes}, images {images}"
        );
    }
}

#[test]
fn particles_draw_in_a_3d_scene_with_no_mesh_on_basic() {
    let mut frame = particle_scene::ring_sparks();
    frame.meshes.clear();
    let mut renderer = CpuRenderer::new(WIDTH, HEIGHT).expect("Basic renderer");
    renderer.render(&frame, None).expect("draw Basic");
    let image = RgbaImage::from_raw(WIDTH, HEIGHT, renderer.rgba().to_vec()).unwrap();
    assert_eq!(bright_rings("particles-ring", &image), None);
}

#[test]
fn the_same_seed_and_steps_give_the_same_capture() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let (first, second) = (particle_scene::ring_sparks(), particle_scene::ring_sparks());
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        let first = renderer.render_to_rgba8(&first, None).expect("draw frame");
        let second = renderer.render_to_rgba8(&second, None).expect("draw frame");
        assert!(first == second, "{level:?}: the two captures differ");
    }
}
