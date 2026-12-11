use super::{animated_strip, posed_strip, start};
use phi_core::{Color, Name, Quat, Transform3D, Vec3};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{
    animator_state, export_scene, load_scene_into_world, Material3D, MaterialFile, Mesh3D,
    MeshShape3D,
};
use serde_json::json;
use std::path::Path;

#[test]
fn a_full_capture_shows_the_box_on_the_moving_tip_bone() {
    let mut app = animated_strip();
    let mut scene = export_scene(&app.world).unwrap();
    let offset = Vec3::new(0.0, 1.15, 0.25);
    let scale = Vec3::splat(0.28);
    let box_material = Material3D::emissive(Color::rgb(1.0, 0.1, 0.03), 2.0);
    let box_file: MaterialFile = box_material
        .without_textures()
        .with_file(None)
        .with_params(None);
    scene.entities.push(
        serde_json::from_value(json!({
            "name": "Mount",
            "bone_attachment": {"model": "Fixture", "bone": "Tip"},
            "transform3d": {"position": offset, "rotation": Quat::IDENTITY, "scale": scale},
            "mesh3d": {"shape": "cube", "material": box_file, "visible": true}
        }))
        .unwrap(),
    );
    load_scene_into_world(&mut app.world, &scene).unwrap();
    let strip = app
        .world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Strip")
        .unwrap()
        .0;
    let material = &mut app
        .world
        .get_component_mut::<Mesh3D>(strip)
        .unwrap()
        .material;
    *material = Material3D::emissive(Color::rgb(0.1, 0.8, 0.3), 2.0);
    material.double_sided = true;

    let model = start(&mut app, 1.0, None);
    app.step_frames(30, 1.0 / 60.0);
    app.tick(1.0 / 120.0);
    assert!((animator_state(&app.world, model).unwrap().time - 0.5).abs() < 0.00001);

    let mut reference_world = posed_strip::strip_world(false);
    let rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2 * (29.5 / 60.0));
    let tip = reference_world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    reference_world
        .get_component_mut::<Transform3D>(tip)
        .unwrap()
        .rotation = rotation;
    let cube = reference_world.spawn();
    reference_world.insert_component(
        cube,
        Transform3D {
            position: Vec3::Y + rotation * offset,
            rotation,
            scale,
        },
    );
    reference_world.insert_component(cube, Mesh3D::new(MeshShape3D::Cube, box_material));

    let mut renderer = HeadlessRenderer::new_with_level(640, 400, Some(RenderLevel::Full)).unwrap();
    assert_eq!(renderer.caps().level, RenderLevel::Full);
    let expected = renderer
        .render_to_rgba8(&FrameDesc::extract(&reference_world), None)
        .unwrap();
    let actual = renderer
        .render_to_rgba8(&FrameDesc::extract(&app.world), None)
        .unwrap();
    assert!(
        expected
            .chunks_exact(4)
            .filter(|p| p[0] > 150 && p[0].saturating_sub(p[1]) > 40)
            .count()
            > 100
    );
    let different = expected
        .chunks_exact(4)
        .zip(actual.chunks_exact(4))
        .filter(|(a, b)| a.iter().zip(b.iter()).any(|(&a, &b)| a.abs_diff(b) > 6))
        .count();
    assert!(
        different <= 32,
        "mount capture differs at {different} pixels"
    );
    if let Some(dir) = std::env::var_os("PHI_ANIMATION_CAPTURE_DIR") {
        let dir = Path::new(&dir);
        for (name, pixels) in [("mount.png", actual), ("mount-reference.png", expected)] {
            image::save_buffer(dir.join(name), &pixels, 640, 400, image::ColorType::Rgba8).unwrap();
        }
    }
}
