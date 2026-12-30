use phi_core::Mat4;
use phi_render::ShadowQuality;
use phi_scene::{load_scene_into_world, MeshSource3D, PointLight, SceneDocument, SpotLight};

use super::*;

const LIGHT: &str = r#"
import phi::material::hooks::{LightInput, LightOutput};

fn light(input: LightInput) -> LightOutput {
    let color = input.light_color * input.attenuation;
    if (input.is_sun) {
        return LightOutput(vec3<f32>(0.0, color.g * input.shadow, color.g * (1.0 - input.shadow)), vec3<f32>(0.0));
    }
    return LightOutput(vec3<f32>(color.r * input.shadow, 0.0, 0.0), vec3<f32>(0.0, 0.0, color.b * input.shadow));
}
"#;

#[test]
fn a_game_light_hook_draws_bands_with_surface_color_and_material_values() {
    const BANDS: &str = r#"
import phi::material::hooks::{LightInput, LightOutput, Surface, SurfaceInput};

struct Params { gain: f32 }
@group(3) @binding(10) var<uniform> params: Params;

fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.albedo = vec4<f32>(0.0, 1.0, 0.0, 1.0);
    return out;
}

fn light(input: LightInput) -> LightOutput {
    let band = select(0.15, 0.80, input.n_dot_l >= 0.8);
    let diffuse = input.albedo * input.light_color * band * params.gain;
    return LightOutput(diffuse, vec3<f32>(0.0));
}
"#;
    let mut frame = FrameDesc::extract(&world_with_params(BANDS, json!({"gain":0.75})));
    frame.sun.color = Color::WHITE;
    frame.sun.direction = Vec3::NEG_Z;
    frame.sun.intensity = 1.0;
    frame.graphics.shadow_quality = ShadowQuality::Off;
    frame.meshes.retain(|mesh| mesh.material.file.is_some());
    let sphere = &mut frame.meshes[0];
    sphere.mesh = MeshSource3D::Shape(MeshShape3D::Sphere);
    sphere.transform = Mat4::from_scale(Vec3::splat(2.0));
    sphere.material.emissive_strength = 0.0;

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
        let [bright, bright_edge, dim, dim_edge] =
            [0, 8, 38, 42].map(|x| sample(&pixels, WIDTH / 2 + x));
        assert!(dim[1] > dim[0].saturating_add(30), "{level:?} {dim:?}");
        assert!(dim[1] > dim[2].saturating_add(30), "{level:?} {dim:?}");
        assert!(
            bright[1] > dim[1].saturating_add(35),
            "{level:?} {bright:?} {dim:?}"
        );
        assert!(bright[1].abs_diff(bright_edge[1]) <= 2, "{level:?}");
        assert!(dim[1].abs_diff(dim_edge[1]) <= 2, "{level:?}");
    }
}

#[test]
fn an_invalid_light_body_draws_the_builtin_material_and_reports_its_source() {
    let frame = FrameDesc::extract(&world(concat!(
        "import phi::material::hooks::{LightInput, LightOutput};\n",
        "\nfn light(input: LightInput) -> LightOutput {\n",
        "    return input.light_color;\n}"
    )));
    let mut builtin = frame.clone();
    for mesh in &mut builtin.meshes {
        mesh.material.file = None;
    }
    let path = AssetPath::new(MATERIAL).unwrap();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let actual = renderer.render_to_rgba8(&frame, None).unwrap();
        let expected = renderer.render_to_rgba8(&builtin, None).unwrap();
        assert_eq!(actual, expected, "{level:?} built-in fallback differs");
        let states = renderer.material_states();
        let Some(MaterialState::Failed(error)) = states.get(&path) else {
            panic!("expected a material error: {states:?}");
        };
        assert_eq!(error.file.to_string(), SHADER);
        assert_eq!(error.function.as_deref(), Some("light"), "{error}");
        assert_eq!(error.line.map(|line| line.get()), Some(3), "{error}");
        assert!(
            error
                .message
                .contains("does not match the declared return type"),
            "{error}"
        );
    }
}

#[test]
fn a_game_light_hook_receives_each_light_and_its_attenuation() {
    let mut world = world(LIGHT);
    let light_position = Transform3D::from_xyz(-0.85, 0.0, 2.0);
    let point = world.spawn();
    world.insert_component(point, light_position);
    world.insert_component(point, PointLight::new(Color::rgb(1.0, 0.0, 0.0), 1.0, 6.0));
    let spot = world.spawn();
    world.insert_component(spot, light_position);
    world.insert_component(
        spot,
        SpotLight {
            color: Color::rgb(0.0, 0.0, 1.0),
            intensity: 1.0,
            range: 6.0,
            inner_angle: 0.2,
            outer_angle: 0.5,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    let mut frame = FrameDesc::extract(&world);
    frame.sun.color = Color::rgb(0.0, 1.0, 0.0);
    frame.sun.intensity = 0.75;
    for mesh in &mut frame.meshes {
        mesh.material.emissive_strength = 0.0;
    }
    let mut farther_point = frame.clone();
    farther_point.point_lights[0].position.z = 5.0;
    let mut turned_spot = frame.clone();
    turned_spot.spot_lights[0].direction = Vec3::X;

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let x = WIDTH / 2 - 32;
        let lit = sample(&renderer.render_to_rgba8(&frame, None).unwrap(), x);
        assert!(lit.iter().all(|value| *value > 50), "{level:?} {lit:?}");
        let far = sample(&renderer.render_to_rgba8(&farther_point, None).unwrap(), x);
        let turned = sample(&renderer.render_to_rgba8(&turned_spot, None).unwrap(), x);
        assert!(
            lit[0] > far[0].saturating_add(30),
            "{level:?} {lit:?} {far:?}"
        );
        assert!(
            lit[2] > turned[2].saturating_add(50),
            "{level:?} {lit:?} {turned:?}"
        );
    }
}

#[test]
fn a_game_light_hook_receives_shadow_separately_from_attenuation() {
    let material = FrameDesc::extract(&world(LIGHT));
    let file = material
        .meshes
        .iter()
        .find_map(|mesh| mesh.material.file)
        .unwrap();
    let mut scene = World::new();
    let document =
        serde_json::from_str::<SceneDocument>(include_str!("../fixtures/sun-shadow.scn")).unwrap();
    load_scene_into_world(&mut scene, &document).unwrap();
    let mut frame = FrameDesc::extract(&scene);
    frame.assets = material.assets;
    frame.environment = material.environment;
    frame.post = material.post;
    frame.sun.color = Color::rgb(0.0, 1.0, 0.0);
    for mesh in &mut frame.meshes {
        mesh.material.file = Some(file);
    }

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        frame.graphics.shadow_quality = ShadowQuality::Off;
        let lit = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.graphics.shadow_quality = ShadowQuality::High;
        let shadow = renderer.render_to_rgba8(&frame, None).unwrap();
        let blue_shadow = lit
            .chunks_exact(4)
            .zip(shadow.chunks_exact(4))
            .filter(|(lit, shadow)| shadow[2] > lit[2].saturating_add(50))
            .count();
        assert!(
            blue_shadow > 50,
            "{level:?} has {blue_shadow} blue shadow pixels"
        );
    }
}

#[test]
fn a_game_light_hook_is_not_called_on_an_unlit_mesh() {
    const RED: &str = r#"
import phi::material::hooks::{LightInput, LightOutput};

fn light(input: LightInput) -> LightOutput {
    return LightOutput(vec3<f32>(4.0, 0.0, 0.0), vec3<f32>(0.0));
}
"#;
    let mut lit = FrameDesc::extract(&world(RED));
    lit.sun.intensity = 1.0;
    for mesh in &mut lit.meshes {
        mesh.material.albedo = Color::rgb(0.0, 0.3, 0.0);
        mesh.material.emissive_strength = 0.0;
    }
    let mut unlit = lit.clone();
    for mesh in &mut unlit.meshes {
        mesh.material.unlit = true;
    }
    let mut builtin = unlit.clone();
    for mesh in &mut builtin.meshes {
        mesh.material.file = None;
    }
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let red = renderer.render_to_rgba8(&lit, None).unwrap();
        let actual = renderer.render_to_rgba8(&unlit, None).unwrap();
        let expected = renderer.render_to_rgba8(&builtin, None).unwrap();
        assert_ne!(
            red, expected,
            "{level:?}: the red light hook changes no pixel"
        );
        assert_eq!(
            actual, expected,
            "{level:?}: the unlit mesh called the light hook"
        );
    }
}
