use image::RgbaImage;
use phi_render::RenderLevel;
use phi_render_wgpu::HeadlessRenderer;

#[path = "support/spot_scene.rs"]
mod spot_scene;

const SIDE: u32 = 256;

fn capture(renderer: &mut HeadlessRenderer, range: f32) -> RgbaImage {
    let pixels = renderer
        .render_to_rgba8(&spot_scene::frame(range), None)
        .unwrap();
    RgbaImage::from_raw(SIDE, SIDE, pixels).unwrap()
}

#[test]
fn a_spot_light_lights_a_soft_cone_on_full_and_standard() {
    let mut images = Vec::new();
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let lit = capture(&mut renderer, 6.0);
        let short = capture(&mut renderer, 2.0);
        if let Some(dir) = std::env::var_os("PHI_SPOT_SCREENSHOT_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            lit.save(dir.join(format!("{level:?}.png"))).unwrap();
        }
        images.push((level, lit, short));
    }

    for (level, lit, short) in images {
        let sample = |image: &RgbaImage, dx| u16::from(image.get_pixel(SIDE / 2 + dx, SIDE / 2)[0]);
        let center = sample(&lit, 0);
        let edge = sample(&lit, 32);
        let outside = sample(&lit, 80);
        assert!(
            center > edge + 20,
            "{level:?}: center {center}, edge {edge}"
        );
        assert!(
            edge > outside + 20,
            "{level:?}: edge {edge}, outside {outside}"
        );
        assert_eq!(outside, sample(&short, 80), "{level:?}: outside the cone");
        assert_eq!(sample(&short, 0), outside, "{level:?}: range limits light");
    }
}

#[test]
fn a_mesh_receives_both_point_and_spot_lights() {
    use phi_core::{Color, Vec3};
    use phi_render::PointLightDesc;
    use phi_scene::LayerMask;
    let mut frame = spot_scene::frame(6.0);
    let spot = frame.spot_lights[0];
    frame.point_lights.push(PointLightDesc {
        position: Vec3::new(2.0, 3.0, 0.0),
        color: Color::rgb(1.0, 0.0, 0.0),
        intensity: 12.0,
        radius: 6.0,
        shadows: false,
        shadow_depth_bias: 0.08,
        shadow_normal_bias: 0.6,
        shadow_caster_mask: LayerMask::ALL,
    });
    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
        let mixed = renderer.render_to_rgba8(&frame, None).unwrap();
        frame.spot_lights.clear();
        let point = renderer.render_to_rgba8(&frame, None).unwrap();
        let mut spot_only = frame.clone();
        spot_only.point_lights.clear();
        spot_only.spot_lights.push(spot);
        let spot_image = renderer.render_to_rgba8(&spot_only, None).unwrap();
        assert!(
            mixed != point && mixed != spot_image,
            "{level:?}: both lights must contribute"
        );
        frame.spot_lights.push(spot);
    }
}

#[test]
fn spots_that_face_away_do_not_hide_the_light_reaching_a_mesh() {
    use phi_core::{Mat4, Vec3};
    use phi_render::MAX_MESH_LIGHTS;
    let mut frame = spot_scene::frame(6.0);
    frame.meshes[0].transform = Mat4::from_scale(Vec3::new(2.0, 1.0, 2.0));
    let reaching = frame.spot_lights[0];
    let mut away = reaching;
    away.direction = Vec3::Y;
    let mut blocked = frame.clone();
    blocked.spot_lights = vec![away; MAX_MESH_LIGHTS];
    blocked.spot_lights.push(reaching);

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let expected = renderer.render_to_rgba8(&frame, None).unwrap();
        let actual = renderer.render_to_rgba8(&blocked, None).unwrap();
        let center = ((SIDE / 2 * SIDE + SIDE / 2) * 4) as usize;
        assert!(expected[center] > 100, "{level:?}: the mesh is lit");
        assert!(
            expected == actual,
            "{level:?}: unlit spots must not hide the reaching spot"
        );
    }
}

#[test]
fn an_equal_angle_spot_lights_its_centre_and_has_a_hard_edge() {
    use phi_render::SpotCone;

    let wide = spot_scene::frame(6.0);
    let mut narrow = wide.clone();
    narrow.spot_lights[0].cone = SpotCone::new(0.2, 0.2);
    let mut dark = wide.clone();
    dark.spot_lights.clear();

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(SIDE, SIDE, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let wide = renderer.render_to_rgba8(&wide, None).unwrap();
        let narrow = renderer.render_to_rgba8(&narrow, None).unwrap();
        let dark = renderer.render_to_rgba8(&dark, None).unwrap();
        let sample = |pixels: &[u8], dx: u32| {
            u16::from(pixels[((SIDE / 2 * SIDE + SIDE / 2 + dx) * 4) as usize])
        };

        let centre = sample(&narrow, 0);
        assert_eq!(centre, sample(&wide, 0), "{level:?}: equal centre");
        assert!(centre > sample(&dark, 0) + 20, "{level:?}: lit centre");

        // In this view the 0.2 radian cone meets the plane about 17 pixels from the centre.
        let outside = 18;
        assert!(
            sample(&wide, outside) > sample(&dark, outside) + 20,
            "{level:?}: the wide cone reaches this pixel"
        );
        assert_eq!(
            sample(&narrow, outside),
            sample(&dark, outside),
            "{level:?}: just outside the equal-angle cone"
        );
    }
}
