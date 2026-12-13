use super::*;
use phi_render::RenderAssets;
use std::sync::Arc;

const PASS: &str = "assets/shaders/hull.wesl";
const HULL: &str = r#"
import phi::material::hooks::{Surface, SurfaceInput, Vertex};
import phi::view::pixel_offset;
struct Params { width: f32, tint: vec4<f32> }
@group(3) @binding(10) var<uniform> params: Params;
fn vertex(input: Vertex) -> Vertex {
    var out = input;
    let n = input.smooth_normal.xy;
    out.clip = pixel_offset(input.clip, vec2<f32>(n.x, -n.y), params.width);
    return out;
}
fn surface(input: SurfaceInput) -> Surface {
    var out = input.surface;
    out.emissive = params.tint.rgb;
    return out;
}
"#;

fn frame(base: &str, params: Value, passes: Value) -> FrameDesc {
    let reader = MemoryReader::default();
    let material = json!({"kind":"mesh","shader":SHADER,"params":params,"passes":passes});
    reader
        .insert(MATERIAL, material.to_string().into_bytes())
        .unwrap();
    reader.insert(SHADER, base.as_bytes().to_vec()).unwrap();
    reader.insert(PASS, HULL.as_bytes().to_vec()).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GameMaterialLoader);
    let file = server.load::<GameMaterial>(MATERIAL).unwrap();
    server
        .wait_ready(&[AssetPath::new(MATERIAL).unwrap()], Duration::from_secs(2))
        .unwrap();
    let mut frame = FrameDesc::extract(&world(GREEN));
    frame.assets = Arc::new(RenderAssets {
        materials: server.assets(),
        ..Default::default()
    });
    frame.meshes.retain(|mesh| mesh.material.file.is_some());
    frame.meshes[0].material.file = Some(file);
    frame
}

#[test]
fn a_front_culled_hull_uses_pass_values_and_an_instance_override() {
    let mut frame = frame(
        GREEN,
        json!({"width":15}),
        json!([
            {"shader":PASS, "cull":"front", "params":{"tint":[0,0,2,1]}}
        ]),
    );
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let count = |pixels: Vec<u8>| {
        pixels
            .chunks_exact(4)
            .filter(|p| p[2] > p[1].saturating_add(80))
            .count()
    };
    let wide = renderer.render_to_rgba8(&frame, None).unwrap();
    assert!(sample(&wide, WIDTH / 2 - 32)[1] > 120);
    let wide_count = count(wide);
    assert!(wide_count > 300);
    let entity = frame.meshes[0].entity.unwrap();
    let width = |pixels: u32| {
        Arc::new(
            [(
                "width".into(),
                phi_scene::MaterialParamValue::Number(pixels.into()),
            )]
            .into(),
        )
    };
    frame.material_params.insert(entity, width(8));
    let thin = count(renderer.render_to_rgba8(&frame, None).unwrap());
    assert!(thin > 0 && thin < wide_count);
    frame.material_params.insert(entity, width(0));
    assert_eq!(count(renderer.render_to_rgba8(&frame, None).unwrap()), 0);
}

#[test]
fn different_types_for_a_shared_name_fail_the_whole_material() {
    let base = r#"
struct Params { width: vec2<f32> }
@group(3) @binding(10) var<uniform> params: Params;
"#;
    let frame = frame(base, json!({}), json!([{"shader":PASS}]));
    let mut renderer =
        HeadlessRenderer::new_with_level(WIDTH, HEIGHT, Some(RenderLevel::Standard)).unwrap();
    let pixels = renderer.render_to_rgba8(&frame, None).unwrap();
    let states = renderer.material_states();
    let Some(MaterialState::Failed(error)) = states.get(&AssetPath::new(MATERIAL).unwrap()) else {
        panic!("{states:?}")
    };
    for text in ["width", "f32", "vec2", "green.wesl", "hull.wesl"] {
        assert!(error.message.contains(text), "{error}");
    }
    assert!(sample(&pixels, WIDTH / 2 - 32)[0] > 120);
}
