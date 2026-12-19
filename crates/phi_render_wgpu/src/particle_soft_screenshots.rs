use std::sync::{Arc, Mutex};

use image::RgbaImage;
use phi_render::{Msaa, RenderLevel};

use super::{
    compare, compare_basic, particle_scene, screenshot_gpu, HeadlessRenderer, HEIGHT, WIDTH,
};

/// True when the level and the sample count give the frame depth that soft edges need.
/// Standard has no frame depth with MSAA.
fn has_soft_edges(level: RenderLevel, msaa: Msaa) -> bool {
    level != RenderLevel::Basic && (level == RenderLevel::Full || msaa == Msaa::Off)
}

/// The puffs go through the floor near row 96. A hard puff keeps its colour down to
/// the floor. A soft puff fades into the floor over its `soft_distance`.
#[test]
fn particles_soft_edges_near_floor() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let frame = particle_scene::soft_floor_puffs();
    let mut failures = Vec::new();
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        for msaa in [Msaa::X4, Msaa::Off] {
            if msaa == Msaa::X4 && !renderer.caps().msaa4_available {
                continue;
            }
            let mut frame = frame.clone();
            frame.graphics.msaa = msaa;
            frame.graphics.fxaa = msaa == Msaa::Off;
            let pixels = renderer.render_to_rgba8(&frame, None).expect("draw frame");
            let reference = match msaa {
                Msaa::X4 => "particles-soft-floor".to_owned(),
                Msaa::Off => "particles-soft-floor-fxaa".to_owned(),
            };
            let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone()).unwrap();
            if let Some(failure) = check_edges(&image, has_soft_edges(level, msaa)) {
                failures.push(format!("{name}-{reference}: {failure}"));
            }
            compare(name, &reference, pixels, &mut failures);
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The columns of the middle of the hard puff on the left and of the soft puff on the right.
const HARD: std::ops::Range<u32> = 88..108;
const SOFT: std::ops::Range<u32> = 148..168;
/// Rows near the top of the puffs, far from the floor, and rows just above the floor.
const TOP: std::ops::Range<u32> = 70..76;
const NEAR_FLOOR: std::ops::Range<u32> = 88..95;

/// A frame with a soft puff and no mesh still prepares the 3D scene, so the puff and the sky
/// draw with the camera of the frame.
#[test]
fn a_soft_puff_with_no_mesh_draws_in_the_sky() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut frame = particle_scene::soft_puff_without_meshes();
    frame.graphics.msaa = Msaa::Off;
    frame.graphics.fxaa = true;
    let mut failures = Vec::new();
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        let pixels = renderer.render_to_rgba8(&frame, None).expect("draw frame");
        let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone()).unwrap();
        let puff = red(&image, 120..136, 50..60);
        if puff < 150.0 {
            failures.push(format!("{name}: the red of the puff is {puff:.1}"));
        }
        compare(name, "particles-soft-sky-fxaa", pixels, &mut failures);
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A split Standard frame still draws its sprites, over the soft particles.
#[test]
fn sprites_draw_over_soft_particles() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut frame = particle_scene::soft_floor_puffs_with_sprite();
    let mut failures = Vec::new();
    for (name, level) in [
        ("full", RenderLevel::Full),
        ("standard", RenderLevel::Standard),
    ] {
        let mut renderer = HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(level), &gpu)
            .expect("headless GPU renderer");
        frame.graphics.msaa = Msaa::Off;
        frame.graphics.fxaa = true;
        let pixels = renderer.render_to_rgba8(&frame, None).expect("draw frame");
        let image = RgbaImage::from_raw(WIDTH, HEIGHT, pixels.clone()).unwrap();
        let cyan = (138..147)
            .flat_map(|x| (78..86).map(move |y| (x, y)))
            .filter(|&(x, y)| {
                let [r, g, b, _] = image.get_pixel(x, y).0;
                b > 150 && g > 120 && r < 120
            })
            .count();
        if cyan < 40 {
            failures.push(format!(
                "{name}: {cyan} cyan sprite pixels over the soft puff"
            ));
        }
        if let Some(failure) = check_edges(&image, true) {
            failures.push(format!("{name}: {failure}"));
        }
        compare(
            name,
            "particles-soft-floor-sprite-fxaa",
            pixels,
            &mut failures,
        );
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Standard with MSAA has no frame depth, so it warns once for each soft effect file.
#[test]
fn standard_with_msaa_warns_once_for_each_soft_effect() {
    let Some(gpu) = screenshot_gpu() else {
        return;
    };
    let mut renderer =
        HeadlessRenderer::new_with_adapter(WIDTH, HEIGHT, Some(RenderLevel::Standard), &gpu)
            .expect("headless GPU renderer");
    if !renderer.caps().msaa4_available {
        return;
    }
    let mut frame = particle_scene::soft_floor_puffs();
    frame.graphics.msaa = Msaa::X4;
    let log = Arc::new(Mutex::new(Vec::new()));
    let writer = log.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(move || Log(writer.clone()))
        .without_time()
        .with_ansi(false)
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        for _ in 0..2 {
            renderer.render_to_rgba8(&frame, None).expect("draw frame");
        }
    });
    let output = String::from_utf8(log.lock().unwrap().clone()).unwrap();
    let message = "assets/effects/soft.vfx has soft edges, but Standard has no frame depth with \
                   MSAA. Use FXAA on Standard.";
    assert_eq!(output.matches(message).count(), 1, "{output}");
    assert!(!output.contains("hard.vfx"), "{output}");
}

/// A log writer that keeps the output for the test.
struct Log(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Basic has no depth texture, so both puffs keep hard edges.
#[test]
fn particles_soft_edges_near_floor_on_basic() {
    compare_basic(
        &[("particles-soft-floor", particle_scene::soft_floor_puffs())],
        |_, image| check_edges(image, false),
    );
}

/// The mean red channel in the given columns and rows.
fn red(image: &RgbaImage, columns: std::ops::Range<u32>, rows: std::ops::Range<u32>) -> f32 {
    let mut sum = 0u32;
    let mut count = 0u32;
    for y in rows {
        for x in columns.clone() {
            sum += u32::from(image.get_pixel(x, y).0[0]);
            count += 1;
        }
    }
    sum as f32 / count as f32
}

/// How much the red of the puff in `columns` drops from its top to the floor.
fn drop_near_floor(image: &RgbaImage, columns: std::ops::Range<u32>) -> f32 {
    red(image, columns.clone(), TOP) - red(image, columns, NEAR_FLOOR)
}

fn check_edges(image: &RgbaImage, soft: bool) -> Option<String> {
    let (hard_drop, soft_drop) = (drop_near_floor(image, HARD), drop_near_floor(image, SOFT));
    let soft_ok = if soft {
        soft_drop > 40.0
    } else {
        soft_drop < 10.0
    };
    (hard_drop >= 10.0 || !soft_ok).then(|| {
        format!(
            "the red drop near the floor is {hard_drop:.1} for the hard puff and {soft_drop:.1} \
             for the soft puff, which must have soft edges: {soft}"
        )
    })
}
