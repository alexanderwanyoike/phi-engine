use phi_render::Msaa;
use phi_render_wgpu::game_shader::{compose_game_shader, ShaderUse};
use phi_scene::{
    CameraClear, GameShaderSource, RenderTextureSize, RenderTextures, TextureCamera3D,
};

use super::*;

#[test]
fn a_game_material_draws_to_a_texture_and_with_four_samples() {
    let mut world = world(GREEN);
    let textures =
        RenderTextures::new([("view".to_owned(), RenderTextureSize::Pixels(WIDTH, HEIGHT))].into())
            .unwrap();
    let target = textures.get("view").unwrap().0;
    world.insert_resource(textures);
    let camera = world.spawn();
    world.insert_component(camera, Transform3D::from_xyz(0.0, 0.0, 4.0));
    world.insert_component(
        camera,
        TextureCamera3D {
            clear: CameraClear::Color(Color::BLACK),
            ..TextureCamera3D::new(target)
        },
    );
    let mut frame = FrameDesc::extract(&world);
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        if renderer.caps().msaa4_available {
            frame.graphics.msaa = Msaa::X4;
        } else {
            frame.graphics.msaa = Msaa::Off;
        }
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let left = sample(&pixels, WIDTH / 2 - 32);
        assert!(left[1] > left[0].saturating_add(60), "{level:?} {left:?}");
        let view = renderer.read_render_texture(target).unwrap();
        let left = view.pixels[((HEIGHT / 2) * WIDTH + WIDTH / 2 - 32) as usize];
        let right = view.pixels[((HEIGHT / 2) * WIDTH + WIDTH / 2 + 32) as usize];
        assert!(left[1] > left[0] + 0.5, "{level:?} texture: {left:?}");
        assert!(right[0] > right[1] + 0.5, "{level:?} texture: {right:?}");
    }
}

#[test]
fn a_pipeline_validation_error_does_not_end_the_frame() {
    const SOURCE: &str = r#"
import phi::material::hooks::{Surface, SurfaceInput};

override intensity: f32;

fn surface(s: SurfaceInput) -> Surface {
    var output = s.surface;
    output.emissive = vec3<f32>(0.0, intensity, 0.0);
    return output;
}
"#;
    let source =
        GameShaderSource::from_bytes(&AssetPath::new(SHADER).unwrap(), SOURCE.as_bytes()).unwrap();
    let level = RenderLevel::Standard;
    compose_game_shader(&source, ShaderUse::Forward { skinned: false }, level).unwrap();
    let frame = FrameDesc::extract(&world(SOURCE));
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
    let left = sample(&pixels, WIDTH / 2 - 32);
    assert!(left[0] > left[1].saturating_add(60), "{left:?}");
    let states = renderer.material_states();
    let Some(MaterialState::Failed(error)) = states.get(&AssetPath::new(MATERIAL).unwrap()) else {
        panic!("expected a failed pipeline: {states:?}");
    };
    assert_eq!(error.file.to_string(), SHADER);
    let message = error.message.to_ascii_lowercase();
    assert!(
        message.contains("constant") || message.contains("override"),
        "{error}"
    );
}

#[test]
fn materials_that_share_a_shader_reuse_its_forward_pipelines() {
    let mut world = world(GREEN);
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    let created = renderer.frame_stats().pipelines_made_during_play;
    let server = world.get_resource_mut::<AssetServer>().unwrap();
    let path = AssetPath::new(SECOND_MATERIAL).unwrap();
    let second = server.load::<GameMaterial>(SECOND_MATERIAL).unwrap();
    server
        .wait_ready(std::slice::from_ref(&path), Duration::from_secs(2))
        .unwrap();
    let entity = world
        .query::<Mesh3D>()
        .into_iter()
        .find(|(_, mesh)| mesh.material.file.is_none())
        .unwrap()
        .0;
    world
        .get_component_mut::<Mesh3D>(entity)
        .unwrap()
        .material
        .file = Some(second);
    let pixels = renderer
        .render_to_rgba8(&FrameDesc::extract(&world), None)
        .unwrap();
    let right = sample(&pixels, WIDTH / 2 + 32);
    assert!(right[1] > right[0].saturating_add(60), "{right:?}");
    assert_eq!(
        renderer.material_states().get(&path),
        Some(&MaterialState::Ready)
    );
    assert_eq!(renderer.frame_stats().pipelines_made_during_play, created);
}
