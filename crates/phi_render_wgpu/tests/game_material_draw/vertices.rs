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
import phi::view::clip;

@if(shadow_depth)
fn vertex(input: Vertex) -> Vertex {
    return input.position;
}

@if(!shadow_depth)
fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.position.x += 0.75;
    out.clip = clip(out.position);
    return out;
}

fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.emissive = vec3<f32>(0.0, 1.0, 0.0);
    return out;
}
"#;
    let mut world = world(SOURCE);
    let camera = world.get_resource_mut::<Camera3D>().unwrap();
    camera.position = Vec3::new(1.5, 2.5, 4.5);
    let sun = world.get_resource_mut::<DirectionalLight>().unwrap();
    sun.direction = Vec3::new(0.6, -1.0, -2.0);
    sun.intensity = 3.0;
    sun.shadows = true;
    let ambient = world.get_resource_mut::<Environment>().unwrap();
    ambient.sky_ambient = Color::rgb(0.4, 0.4, 0.4);
    ambient.ground_ambient = Color::rgb(0.4, 0.4, 0.4);
    let floor = world.spawn();
    world.insert_component(
        floor,
        Transform3D::from_xyz(0.0, -0.51, 0.0).with_scale(Vec3::new(8.0, 1.0, 8.0)),
    );
    world.insert_component(
        floor,
        Mesh3D::new(MeshShape3D::Plane, Material3D::pbr(Color::WHITE, 0.0, 0.8)),
    );
    let mut game = FrameDesc::extract(&world);
    game.graphics.shadow_quality = ShadowQuality::High;
    game.graphics.ambient_occlusion = AmbientOcclusion::High;
    let mut builtin = game.clone();
    for mesh in &mut builtin.meshes {
        mesh.material.file = None;
    }
    let path = AssetPath::new(MATERIAL).unwrap();
    let mut no_shadow = builtin.clone();
    no_shadow.graphics.shadow_quality = ShadowQuality::Off;
    let mut no_ao = builtin.clone();
    no_ao.graphics.ambient_occlusion = AmbientOcclusion::Off;
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let expected = renderer.render_to_rgba8(&builtin, None).unwrap();
        let without_shadow = renderer.render_to_rgba8(&no_shadow, None).unwrap();
        assert!(
            expected != without_shadow,
            "{level:?} reference casts a shadow"
        );
        if level == RenderLevel::Full
            && renderer.caps().limits.max_storage_textures_per_shader_stage >= 5
        {
            let without_ao = renderer.render_to_rgba8(&no_ao, None).unwrap();
            assert!(expected != without_ao, "reference has ambient occlusion");
        }
        let actual = renderer.render_to_rgba8(&game, None).unwrap();
        assert!(
            actual == expected,
            "{level:?} invalid depth variant used the game material"
        );
        let states = renderer.material_states();
        let Some(MaterialState::Failed(error)) = states.get(&path) else {
            panic!("expected a material error: {states:?}");
        };
        assert_eq!(error.file.to_string(), SHADER);
        assert_eq!(error.function.as_deref(), Some("vertex"), "{error}");
        assert_eq!(error.line.map(|line| line.get()), Some(5), "{error}");
        assert!(
            error
                .message
                .contains("does not match the declared return type"),
            "{error}"
        );
    }
}

#[test]
fn offscreen_surface_materials_leave_room_for_the_visible_instance() {
    let mut frame = FrameDesc::extract(&world(GREEN));
    frame.graphics.shadow_quality = ShadowQuality::Off;
    let visible = *frame
        .meshes
        .iter()
        .find(|mesh| mesh.material.file.is_some())
        .unwrap();
    let mut hidden = visible;
    hidden.transform.w_axis.x += 20.0;
    // These share one batch and exceed the instance buffer if the surface shader disables culling.
    frame.meshes = vec![hidden; 5000];
    frame.meshes.push(visible);
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
    let left = sample(&pixels, WIDTH / 2 - 32);
    assert!(
        left[1] > left[0].saturating_add(60),
        "missing green cube: {left:?}"
    );
}

#[test]
fn a_vertex_hook_can_bring_an_offscreen_mesh_into_view() {
    const SOURCE: &str = r#"
import phi::material::hooks::Vertex;
import phi::view::clip;

fn vertex(input: Vertex) -> Vertex {
    var out = input;
    out.position.x -= 20.0;
    out.clip = clip(out.position);
    return out;
}
"#;
    let mut frame = FrameDesc::extract(&world(SOURCE));
    frame.graphics.shadow_quality = ShadowQuality::Off;
    frame.meshes.retain(|mesh| mesh.material.file.is_some());
    frame.meshes[0].transform.w_axis.x += 20.0;
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
    let left = sample(&pixels, WIDTH / 2 - 32);
    assert!(
        left[0] > left[1].saturating_add(60),
        "missing red cube: {left:?}"
    );
}
