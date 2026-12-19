#[path = "../../../phi_scene/tests/gltf_fixture/skinned_mesh.rs"]
mod skinned_mesh;

use phi_core::{Name, Quat, Transform3D, Vec3};
use phi_render::{FrameDesc, RenderLevel};
use phi_render_wgpu::HeadlessRenderer;
use phi_scene::Camera3D;
use serde_json::{json, Value};

use super::{glb, material_maps, model_world, HEIGHT, WIDTH};

/// The skinned strip with UV0 across its width and one material, whose maps use this image.
fn skin_with_image(material: Value, pixels: [u8; 8]) -> Vec<u8> {
    let (mut root, mut bin) = skinned_mesh::skinned_mesh();
    let uv_bytes = (0..6).flat_map(|row| {
        let v = row as f32 / 5.0;
        [0.0_f32, v, 1.0, v]
    });
    let uv_view = material_maps::view(&mut bin, uv_bytes.flat_map(f32::to_le_bytes));
    let image_view = material_maps::view(&mut bin, material_maps::png(pixels));
    let views = root["bufferViews"].as_array_mut().unwrap();
    let index = views.len();
    views.extend([uv_view, image_view]);
    let accessors = root["accessors"].as_array_mut().unwrap();
    let uv = accessors.len();
    accessors.push(json!({"bufferView":index,"componentType":5126,"count":12,"type":"VEC2"}));
    let primitive = &mut root["meshes"][0]["primitives"][0];
    primitive["attributes"]["TEXCOORD_0"] = json!(uv);
    primitive["material"] = json!(0);
    root["materials"] = json!([material]);
    root["images"] = json!([{"bufferView":index+1,"mimeType":"image/png"}]);
    root["samplers"] = json!([{"wrapS":33071,"wrapT":33071,"magFilter":9728,"minFilter":9728}]);
    root["textures"] = json!([{"source":0,"sampler":0}]);
    root["buffers"][0]["byteLength"] = json!(bin.len());
    glb::glb(root, bin)
}

fn textured_skin() -> Vec<u8> {
    skin_with_image(
        json!({
            "pbrMetallicRoughness": {
                "baseColorTexture": {"index":0},
                "metallicFactor": 0,
                "roughnessFactor": 1
            }
        }),
        [255, 0, 0, 255, 0, 255, 0, 255],
    )
}

fn assert_colours(pixels: &[u8], level: RenderLevel) {
    for colour in [0, 1] {
        let count = pixels
            .chunks_exact(4)
            .filter(|p| {
                p[colour].saturating_sub(p[1 - colour]) > 40 && p[colour].saturating_sub(p[2]) > 40
            })
            .count();
        assert!(
            count > 400,
            "{level:?} posed strip colour {colour}: {count} pixels"
        );
    }
}

#[test]
fn full_and_standard_draw_a_textured_skin_in_a_non_rest_pose() {
    let mut world = model_world(textured_skin());
    let camera = world.get_resource_mut::<Camera3D>().unwrap();
    camera.position = Vec3::new(-0.5, 1.0, 4.0);
    camera.target = Vec3::new(-0.5, 1.0, 0.0);
    let rest = FrameDesc::extract(&world);
    let tip = world
        .query::<Name>()
        .into_iter()
        .find(|(_, name)| name.0 == "Tip")
        .unwrap()
        .0;
    world
        .get_component_mut::<Transform3D>(tip)
        .unwrap()
        .rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let posed = FrameDesc::extract(&world);
    assert_eq!(posed.meshes.len(), 1);
    let mesh = &posed.meshes[0];
    assert!(mesh.material.base_color_texture.is_some());
    let skin = mesh.skin.unwrap();
    assert_eq!(skin.matrices(&posed.joint_matrices).unwrap().len(), 2);
    assert_ne!(rest.joint_matrices, posed.joint_matrices);

    for level in [RenderLevel::Full, RenderLevel::Standard] {
        let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(level)).unwrap();
        assert_eq!(renderer.caps().level, level);
        let straight = renderer.render_to_rgba8(&rest, None).unwrap();
        let bent = renderer.render_to_rgba8(&posed, None).unwrap();
        assert_colours(&bent, level);
        let changed = straight
            .chunks_exact(4)
            .zip(bent.chunks_exact(4))
            .filter(|(a, b)| a.iter().zip(*b).any(|(&a, &b)| a.abs_diff(b) > 40))
            .count();
        assert!(changed > 1000, "{level:?}: only {changed} pixels changed");
        if let Some(dir) = std::env::var_os("PHI_MATERIAL_CAPTURE_DIR") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            for (name, pixels) in [("rest", straight), ("posed", bent)] {
                image::save_buffer(
                    dir.join(format!("{level:?}-skin-{name}.png")),
                    &pixels,
                    WIDTH,
                    HEIGHT,
                    image::ColorType::Rgba8,
                )
                .unwrap();
            }
        }
    }
}
