//! Pictures of the first night from the game camera, with burning and dark lamps.

use std::path::Path;

use phi_core::Vec3;
use phi_engine::render::{with_frame, FrameDesc, HeadlessRenderer, RenderLevel};

use crate::game::{Game, LAMPS};

const WIDTH: u32 = 640;
const HEIGHT: u32 = 400;

/// The tray of a lamp is 0.27 m below its light. As a caster of that light, it would put a dark
/// disc of about 2.4 m on the ground, so this ring is inside that disc.
const RING: f32 = 1.5;

/// The ring points within this angle of the warden can be in its shadow.
const WARDEN_SHADOW: f32 = 50f32.to_radians();

/// Walks the same way in two games, and lights the lamps only in the first one. The warden
/// takes more oil at the hearth after each lamp but the last one, as in
/// `Game::light_every_lamp`, and then stands at the last lamp.
fn burning_and_dark(lamps: &[&str]) -> [Game; 2] {
    [true, false].map(|burning| {
        let mut game = Game::start_without_glooms();
        for (index, lamp) in lamps.iter().enumerate() {
            game.walk_to(lamp, 1.4);
            game.hold("light", burning);
            game.run(1.5);
            game.hold("light", false);
            if index + 1 < lamps.len() {
                game.walk_to("Hearth", 2.0);
                game.run(2.0);
            }
        }
        game.run(0.5);
        game
    })
}

/// The frame without the interface, which covers a part of the ground.
fn render(game: &mut Game, level: RenderLevel) -> Vec<u8> {
    with_frame(&mut game.app.world, |frame, _| {
        let mut frame = frame.clone();
        frame.ui = Default::default();
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level))
            .expect("headless renderer")
            .render_to_rgba8(&frame, None)
            .expect("GPU picture")
    })
}

/// The mean grey value of the 3 x 3 pixels at each point on the half of the ring around the foot
/// of the lamp that faces the camera. In the picture, the head of the lamp hides the other half.
/// A point outside the picture, or in the shadow of the warden, gives None.
fn ring_greys(game: &Game, rgba: &[u8], lamp: &str) -> Vec<Option<f32>> {
    let frame = game.app.world.get_resource::<FrameDesc>().unwrap();
    let view_projection = frame
        .camera_3d
        .view_projection(WIDTH as f32 / HEIGHT as f32);
    let foot = game.position(lamp) * Vec3::new(1.0, 0.0, 1.0);
    let warden = (game.position("Warden") * Vec3::new(1.0, 0.0, 1.0) - foot).normalize_or_zero();
    (0..=4)
        .map(|step| {
            let angle = step as f32 * std::f32::consts::FRAC_PI_4;
            let direction = Vec3::new(angle.cos(), 0.0, angle.sin());
            if direction.dot(warden) > WARDEN_SHADOW.cos() {
                return None;
            }
            let point = foot + direction * RING;
            let clip = view_projection.project_point3(point);
            let x = ((clip.x + 1.0) * 0.5 * WIDTH as f32) as i64;
            let y = ((1.0 - clip.y) * 0.5 * HEIGHT as f32) as i64;
            if x < 1 || y < 1 || x >= i64::from(WIDTH) - 1 || y >= i64::from(HEIGHT) - 1 {
                return None;
            }
            let mut sum = 0.0;
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let index = (((y + dy) * i64::from(WIDTH) + x + dx) * 4) as usize;
                    sum += rgba[index..index + 3]
                        .iter()
                        .map(|&value| f32::from(value))
                        .sum::<f32>()
                        / 3.0;
                }
            }
            Some(sum / 9.0)
        })
        .collect()
}

fn save(rgba: &[u8], name: &str) {
    if let Ok(folder) = std::env::var("PHI_SCREENSHOT_DIR") {
        image::RgbaImage::from_raw(WIDTH, HEIGHT, rgba.to_vec())
            .unwrap()
            .save(Path::new(&folder).join(format!("{name}.png")))
            .unwrap();
    }
}

/// The owner saw a wrong shadow at a lit lamp. No fitting of a burning lamp may put its own
/// ground in shadow, so the ground all round its foot is brighter than at a dark lamp.
#[test]
fn the_ground_all_round_the_foot_of_a_burning_lamp_is_lit() {
    for (case, lamps) in [("one-lamp", &["Lamp2"][..]), ("all-lamps", &LAMPS[..])] {
        let [mut burning, mut dark] = burning_and_dark(lamps);
        for level in [RenderLevel::Full, RenderLevel::Standard] {
            let lit = render(&mut burning, level);
            let unlit = render(&mut dark, level);
            save(&lit, &format!("{case}-{level:?}"));
            save(&unlit, &format!("{case}-dark-{level:?}"));
            let mut checked = 0;
            for lamp in lamps.iter().filter(|lamp| burning.brightness(lamp) > 0.0) {
                let greys = ring_greys(&burning, &lit, lamp)
                    .into_iter()
                    .zip(ring_greys(&dark, &unlit, lamp));
                for (step, (lit, dark)) in greys.enumerate() {
                    let (Some(lit), Some(dark)) = (lit, dark) else {
                        continue;
                    };
                    checked += 1;
                    assert!(
                        lit > dark + 8.0,
                        "{case} {level:?}: point {step} at {lamp} has grey {lit}, and {dark} when dark"
                    );
                }
            }
            assert!(
                checked >= 3,
                "{case} {level:?}: only {checked} points are in the picture"
            );
        }
    }
}
