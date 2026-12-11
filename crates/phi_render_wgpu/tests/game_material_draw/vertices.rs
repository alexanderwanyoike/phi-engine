use phi_render::{AmbientOcclusion, ShadowQuality};

use super::*;

#[test]
fn a_vertex_offset_in_pixels_is_constant_at_two_view_sizes() {
    const SOURCE: &str = r#"
import phi::material::hooks::Vertex;
import phi::view::pixel_offset;

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.clip = pixel_offset(input.clip, vec2<f32>(1.0, 0.5), 16.0);
    return out;
}
"#;
    let mut shifted = FrameDesc::extract(&world(SOURCE));
    shifted.graphics.ambient_occlusion = AmbientOcclusion::Off;
    shifted.graphics.shadow_quality = ShadowQuality::Off;
    shifted.meshes.retain(|mesh| mesh.material.file.is_some());
    let mut builtin = shifted.clone();
    builtin.meshes[0].material.file = None;
    for (width, height) in [(WIDTH, HEIGHT), (WIDTH * 2, HEIGHT * 2)] {
        let mut renderer =
            HeadlessRenderer::new_with_level(width, height, Some(RenderLevel::Standard)).unwrap();
        let edge = |pixels: &[u8]| {
            let foreground = |pixel: &[u8]| pixel[0] > pixel[1].saturating_add(60);
            let x = pixels
                .chunks_exact((width * 4) as usize)
                .filter_map(|row| row.chunks_exact(4).position(foreground))
                .min()
                .unwrap();
            let y = pixels
                .chunks_exact((width * 4) as usize)
                .position(|row| row.chunks_exact(4).any(foreground))
                .unwrap();
            (x, y)
        };
        let (x, y) = edge(&renderer.render_to_rgba8(&builtin, None).unwrap());
        let (shifted_x, shifted_y) = edge(&renderer.render_to_rgba8(&shifted, None).unwrap());
        assert!(
            shifted_x.abs_diff(x + 16) <= 1,
            "{width}: {x} -> {shifted_x}"
        );
        assert!(
            shifted_y.abs_diff(y + 8) <= 1,
            "{height}: {y} -> {shifted_y}"
        );
    }
}

#[test]
fn a_vertex_error_in_the_shadow_variant_falls_back_in_every_pass() {
    const SOURCE: &str = r#"import phi::material::hooks::{Surface, SurfaceInput, Vertex};

@if(shadow_depth)
fn vertex(input: Vertex) -> Vertex {
    return input.position;
}

fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.emissive = vec3<f32>(0.0, 1.0, 0.0);
    return out;
}
"#;
    let game = FrameDesc::extract(&world(SOURCE));
    let mut builtin = game.clone();
    for mesh in &mut builtin.meshes {
        mesh.material.file = None;
    }
    let path = AssetPath::new(MATERIAL).unwrap();
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let actual = renderer.render_to_rgba8(&game, None).unwrap();
    let expected = renderer.render_to_rgba8(&builtin, None).unwrap();
    assert!(
        actual == expected,
        "the invalid depth variant used the game material"
    );
    let states = renderer.material_states();
    let Some(MaterialState::Failed(error)) = states.get(&path) else {
        panic!("expected a material error: {states:?}");
    };
    assert_eq!(error.file.to_string(), SHADER);
    assert_eq!(error.function.as_deref(), Some("vertex"), "{error}");
    assert_eq!(error.line.map(|line| line.get()), Some(4), "{error}");
}
