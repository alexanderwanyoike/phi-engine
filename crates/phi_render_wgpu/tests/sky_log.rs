//! Tests that a failed game sky logs its error once.
#![cfg(all(not(target_arch = "wasm32"), feature = "shader-composer"))]

use phi_render_wgpu::HeadlessRenderer;
use serde_json::json;

#[path = "support/log_lines.rs"]
mod log_lines;
#[path = "support/sky_world.rs"]
mod sky_world;
use log_lines::log_lines;
use sky_world::{render, world, MATERIAL, SHADER};

const TINT_SKY: &str = include_str!("fixtures/skies/tint.wesl");
const TYPE_ERROR_SKY: &str = include_str!("fixtures/skies/type-error.wesl");

#[test]
fn a_failed_sky_logs_its_error_once_with_the_file() {
    let bad_shader = world(TYPE_ERROR_SKY, json!({}), json!({}));
    let bad_param = world(TINT_SKY, json!({}), json!({ "tnt": [1.0, 0.0, 0.0, 1.0] }));
    for (world, file) in [
        (bad_shader, format!("{SHADER}: in fn sky (line 4)")),
        (bad_param, format!("{MATERIAL}:")),
    ] {
        let mut renderer = HeadlessRenderer::new_with_level(32, 32, None).unwrap();

        let lines = log_lines(|| {
            for _ in 0..3 {
                render(&mut renderer, &world);
            }
        });

        let failures: Vec<_> = lines
            .iter()
            .filter(|line| line.contains("Draw the gradient sky"))
            .collect();
        assert_eq!(failures.len(), 1, "{lines:#?}");
        assert!(failures[0].contains(&file), "{failures:?}");
        assert!(
            failures[0].contains(&format!("material={MATERIAL} ")),
            "{failures:?}"
        );
    }
}
