//! Frames of ribbons behind moving entities, in 3D and in 2D, each with a texture view.

use phi_core::{Entity, Transform2D, Transform3D, Vec2, Vec3};
use phi_render::FrameDesc;
use serde_json::{json, Value};

use super::particle_scene::{ParticleScene, CYAN, SMOKE_ORANGE, STEP};

/// The distance that a trail entity moves in each step.
const STRIDE: f32 = 0.1;

const LEFT: &str = "assets/effects/left.vfx";
const PORTAL: &str = "assets/effects/portal.vfx";

/// A world ribbon with one point for each half unit of movement, and the given look fields.
/// The points are far apart, so separate quads would leave gaps.
fn ribbon(width: f32, look: Value) -> Value {
    let mut emitter = json!({
        "name": "trail", "lifetime": 10, "space": "world", "rate_per_unit": 2,
        "size": width, "draw": { "kind": "ribbon" },
    });
    emitter
        .as_object_mut()
        .unwrap()
        .extend(look.as_object().unwrap().clone());
    json!({ "emitters": [emitter] })
}

/// The point at `distance` along the lines through `corners`.
fn along(corners: &[Vec2], mut distance: f32) -> Vec2 {
    for pair in corners.windows(2) {
        let length = pair[0].distance(pair[1]);
        if distance <= length {
            return pair[0].lerp(pair[1], distance / length);
        }
        distance -= length;
    }
    corners[corners.len() - 1]
}

/// Moves each entity along its corners by `STRIDE` in each step, from its first corner, until
/// the longest walk ends.
fn walk(scene: &mut ParticleScene, trails: &[(Entity, &[Vec2])]) {
    let length = |corners: &[Vec2]| corners.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>();
    let longest = trails
        .iter()
        .map(|(_, corners)| length(corners))
        .fold(0.0, f32::max);
    let steps = (longest / STRIDE).ceil() as u32;
    for step in 0..=steps {
        for (entity, corners) in trails {
            let point = along(corners, step as f32 * STRIDE);
            let world = &mut scene.app.world;
            if let Some(transform) = world.get_component_mut::<Transform3D>(*entity) {
                transform.position = point.extend(transform.position.z);
            } else if let Some(transform) = world.get_component_mut::<Transform2D>(*entity) {
                transform.position = point;
            }
        }
        scene.app.step_frames(1, STEP);
    }
}

/// On the left, an alpha ribbon with a red and blue checker image turns a sharp corner. On the
/// right, a screen shows a texture view of an additive cyan ribbon on a zigzag path.
pub fn ribbons_3d() -> FrameDesc {
    let checker = json!({ "image": "assets/images/checker.png", "filter": "pixelated" });
    let mut scene = ParticleScene::new(&[
        (LEFT, ribbon(0.2, checker)),
        (
            PORTAL,
            ribbon(0.3, json!({ "color": CYAN, "blend": "add" })),
        ),
    ]);
    let layer = scene.portal_view_3d(Vec3::new(20.0, 0.7, 4.0), Vec3::new(2.0, 0.7, 0.0));
    let left = scene.effect(LEFT, Transform3D::default());
    let portal = scene.effect(PORTAL, Transform3D::default());
    scene.app.world.insert_component(portal, layer);
    walk(
        &mut scene,
        &[
            (
                left,
                &[
                    Vec2::new(-3.4, 0.3),
                    Vec2::new(-1.4, 0.3),
                    Vec2::new(-1.4, 1.9),
                ],
            ),
            (
                portal,
                &[
                    Vec2::new(18.4, 0.0),
                    Vec2::new(19.2, 1.4),
                    Vec2::new(20.0, 0.0),
                    Vec2::new(20.8, 1.4),
                ],
            ),
        ],
    );
    scene.frame(0)
}

/// On the left, an orange alpha ribbon turns a sharp corner. On the right, a sprite shows a 2D
/// texture view of an additive cyan ribbon on a zigzag path.
pub fn ribbons_2d() -> FrameDesc {
    let mut scene = ParticleScene::new_2d(&[
        (
            LEFT,
            ribbon(0.3, json!({ "color": SMOKE_ORANGE, "shape": "quad" })),
        ),
        (
            PORTAL,
            ribbon(0.3, json!({ "color": CYAN, "blend": "add" })),
        ),
    ]);
    let layer = scene.portal_view_2d(Vec2::new(20.0, 0.0), Vec2::new(2.8, 0.0));
    let left = scene.effect(LEFT, Transform2D::default());
    let portal = scene.effect(PORTAL, Transform2D::default());
    scene.app.world.insert_component(portal, layer);
    walk(
        &mut scene,
        &[
            (
                left,
                &[
                    Vec2::new(-4.6, -1.8),
                    Vec2::new(-1.6, -1.8),
                    Vec2::new(-1.6, 1.8),
                ],
            ),
            (
                portal,
                &[
                    Vec2::new(18.2, -1.0),
                    Vec2::new(19.1, 1.0),
                    Vec2::new(20.0, -1.0),
                    Vec2::new(20.9, 1.0),
                ],
            ),
        ],
    );
    scene.frame(0)
}
