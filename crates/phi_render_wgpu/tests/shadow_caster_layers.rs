use image::RgbaImage;
use phi_core::{Mat4, Vec3};
use phi_render::{AmbientOcclusion, FrameDesc, RenderLevel, ShadowQuality};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::{LayerMask, MeshShape3D, MeshSource3D, ViewLayerNames, ViewLayerSelection};

#[path = "support/point_shadow_scene.rs"]
mod point_shadow_scene;
#[path = "support/spot_shadow_scene.rs"]
mod spot_shadow_scene;

const WIDTH: u32 = 320;
const HEIGHT: u32 = 192;
const FITTINGS: &str = "fittings";
const LEVELS: [RenderLevel; 2] = [RenderLevel::Full, RenderLevel::Standard];

struct Scene {
    frame: FrameDesc,
    default_only: LayerMask,
    no_layer: LayerMask,
}

/// Two boxes of the same mesh share one instanced draw. The first box is on the default
/// layer, and the second box (the fitting) is on the fittings layer.
fn scene(mut frame: FrameDesc) -> Scene {
    let names = ViewLayerNames::new(vec![FITTINGS.to_owned()]).unwrap();
    let cube = frame
        .meshes
        .iter()
        .position(|mesh| mesh.mesh == MeshSource3D::Shape(MeshShape3D::Cube))
        .unwrap();
    let mut fitting = frame.meshes[cube];
    fitting.transform = Mat4::from_translation(Vec3::new(1.8, 0.5, 2.0));
    fitting.layer_bit = names.layer(FITTINGS).unwrap().bit();
    frame.meshes.push(fitting);
    frame.graphics.shadow_quality = ShadowQuality::High;
    frame.graphics.ambient_occlusion = AmbientOcclusion::Off;
    Scene {
        frame,
        default_only: names
            .mask(&ViewLayerSelection::Names(vec!["default".to_owned()]))
            .unwrap(),
        no_layer: names.mask(&ViewLayerSelection::Names(Vec::new())).unwrap(),
    }
}

fn without_fitting_shadow(frame: &FrameDesc) -> FrameDesc {
    let mut frame = frame.clone();
    frame.meshes.last_mut().unwrap().not_shadow_caster = true;
    frame
}

fn without_shadows(frame: &FrameDesc) -> FrameDesc {
    let mut frame = frame.clone();
    for mesh in &mut frame.meshes {
        mesh.not_shadow_caster = true;
    }
    frame
}

fn darkened_pixels(lit: &[u8], shadowed: &[u8]) -> usize {
    lit.as_chunks::<4>()
        .0
        .iter()
        .zip(shadowed.as_chunks::<4>().0)
        .filter(|(a, b)| i16::from(a[0]) - i16::from(b[0]) > 20)
        .count()
}

fn save(name: &str, level: RenderLevel, pixels: Vec<u8>) {
    if let Some(dir) = std::env::var_os("PHI_SHADOW_CASTER_LAYERS_SCREENSHOT_DIR") {
        let path = std::path::Path::new(&dir).join(format!("{name}-{level:?}.png"));
        RgbaImage::from_raw(WIDTH, HEIGHT, pixels)
            .unwrap()
            .save(path)
            .unwrap();
    }
}

/// The light whose caster mask `mask` returns casts the shadows of the meshes on its layers only.
fn assert_light_casts_its_layers(
    name: &str,
    mut scene: Scene,
    mask: impl Fn(&mut FrameDesc) -> &mut LayerMask,
) {
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        *mask(&mut scene.frame) = LayerMask::ALL;
        let every_layer = renderer.render_to_rgba8(&scene.frame, None).unwrap();
        let expected = renderer
            .render_to_rgba8(&without_fitting_shadow(&scene.frame), None)
            .unwrap();
        let fitting_shadow = darkened_pixels(&expected, &every_layer);
        save(&format!("{name}-all"), level, every_layer);
        save(&format!("{name}-no-fitting"), level, expected.clone());
        assert!(
            fitting_shadow > 100,
            "{name} {level:?}: only {fitting_shadow} pixels of fitting shadow"
        );
        *mask(&mut scene.frame) = scene.default_only;
        let default_only = renderer.render_to_rgba8(&scene.frame, None).unwrap();
        assert!(
            default_only == expected,
            "{name} {level:?}: the fitting must not cast from a default-only light"
        );
        *mask(&mut scene.frame) = scene.no_layer;
        let no_layer = renderer.render_to_rgba8(&scene.frame, None).unwrap();
        let unshadowed = renderer
            .render_to_rgba8(&without_shadows(&scene.frame), None)
            .unwrap();
        assert!(
            darkened_pixels(&unshadowed, &default_only) > 100,
            "{name} {level:?}: the default box must still cast"
        );
        assert!(
            no_layer == unshadowed,
            "{name} {level:?}: an empty mask casts no shadow"
        );
        save(name, level, default_only);
    }
}

#[test]
fn a_point_light_casts_only_the_meshes_on_its_layers() {
    assert_light_casts_its_layers("point", scene(point_shadow_scene::frame(true)), |frame| {
        &mut frame.point_lights[0].shadow_caster_mask
    });
}

#[test]
fn a_spot_light_casts_only_the_meshes_on_its_layers() {
    assert_light_casts_its_layers("spot", scene(spot_shadow_scene::frame(true)), |frame| {
        &mut frame.spot_lights[0].shadow_caster_mask
    });
}

fn sun_scene() -> Scene {
    let mut scene = scene(point_shadow_scene::frame(false));
    scene.frame.point_lights.clear();
    scene.frame.sun.direction = Vec3::new(-0.6, -1.0, 0.4).normalize();
    scene.frame.sun.intensity = 3.0;
    scene.frame.sun.shadows = true;
    scene
}

#[test]
fn the_sun_casts_only_the_meshes_on_its_layers() {
    assert_light_casts_its_layers("sun", sun_scene(), |frame| {
        &mut frame.sun.shadow_caster_mask
    });
}

#[test]
fn a_mesh_outside_a_point_light_mask_keeps_its_sun_shadow() {
    let mut scene = sun_scene();
    let mut lamp = point_shadow_scene::frame(true).point_lights[0];
    // A dim lamp, so that its light does not hide the sun shadow.
    lamp.intensity = 1.0;
    lamp.shadow_caster_mask = scene.default_only;
    scene.frame.point_lights.push(lamp);
    for level in LEVELS {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        let shadowed = renderer.render_to_rgba8(&scene.frame, None).unwrap();
        let mut sun_only = scene.frame.clone();
        sun_only.sun.shadow_caster_mask = scene.default_only;
        let without_sun_shadow = renderer.render_to_rgba8(&sun_only, None).unwrap();
        let sun_shadow = darkened_pixels(&without_sun_shadow, &shadowed);
        assert!(
            sun_shadow > 100,
            "{level:?}: only {sun_shadow} pixels of the fitting sun shadow"
        );
        save("sun-and-point", level, shadowed);
    }
}
