use phi_render::ShadowQuality;
use phi_scene::{load_scene_into_world, PointLight, SceneDocument, SpotLight};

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
