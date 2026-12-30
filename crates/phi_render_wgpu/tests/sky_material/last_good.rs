//! Which sky draws when the newest version of a sky material has an error.

use super::*;

const LEVEL: Option<RenderLevel> = Some(RenderLevel::Standard);

fn set_sky(world: &mut World, material: &str, params: Value) {
    let patch =
        serde_json::from_value(json!({ "sky": { "material": material, "params": params } }))
            .unwrap();
    apply_scene_command(world, SceneCommand::SetEnvironment(patch)).unwrap();
}

fn wait_ready(world: &mut World, material: &str) {
    world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .wait_ready(&[AssetPath::new(material).unwrap()], Duration::from_secs(2))
        .unwrap();
}

#[test]
fn another_sky_material_with_an_error_draws_the_gradient_and_not_the_old_sky() {
    const OTHER: &str = "assets/materials/other-sky.mat";
    const OTHER_SHADER: &str = "assets/shaders/other-sky.wesl";
    let reader = MemoryReader::default();
    let mut world = world_from(reader.clone(), RED_SKY, json!({}), json!({}));
    look(&mut world, Vec3::ZERO, Vec3::Z);
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, LEVEL).unwrap();
    let old_sky = render(&mut renderer, &world);

    let other = json!({ "kind": "sky", "shader": OTHER_SHADER }).to_string();
    reader.insert(OTHER, other.into_bytes()).unwrap();
    reader
        .insert(OTHER_SHADER, TYPE_ERROR_SKY.as_bytes().to_vec())
        .unwrap();
    set_sky(&mut world, OTHER, json!({}));
    wait_ready(&mut world, OTHER);
    let pixels = render(&mut renderer, &world);

    assert!(matches!(
        renderer
            .material_states()
            .get(&AssetPath::new(OTHER).unwrap()),
        Some(MaterialState::Failed(_))
    ));
    world.insert_resource(Sky::default());
    let gradient = render(&mut renderer, &world);
    assert!(old_sky != gradient);
    assert!(
        pixels == gradient,
        "the other sky did not draw the gradient"
    );
}

#[test]
fn a_saved_shader_that_waits_for_new_scene_params_shows_when_the_scene_sets_them() {
    let reader = MemoryReader::default();
    let red = json!({ "tint": [1.0, 0.0, 0.0, 1.0] });
    let mut world = world_from(reader.clone(), TINT_SKY, json!({}), red);
    look(&mut world, Vec3::ZERO, Vec3::Z);
    let mut renderer = HeadlessRenderer::new_with_level(WIDTH, HEIGHT, LEVEL).unwrap();
    let old_sky = render(&mut renderer, &world);

    let renamed = TINT_SKY.replace("tint", "shade");
    reader.insert(SHADER, renamed.into_bytes()).unwrap();
    world
        .get_resource_mut::<AssetServer>()
        .unwrap()
        .reload_changed([AssetPath::new(SHADER).unwrap().file()]);
    wait_ready(&mut world, MATERIAL);
    assert!(
        render(&mut renderer, &world) == old_sky,
        "the last good sky is gone"
    );

    set_sky(
        &mut world,
        MATERIAL,
        json!({ "shade": [0.0, 0.0, 1.0, 1.0] }),
    );
    let [r, _, b] = centre(&render(&mut renderer, &world));

    assert!(b > r.saturating_add(100), "{r}, {b}");
    assert_eq!(
        renderer
            .material_states()
            .get(&AssetPath::new(MATERIAL).unwrap()),
        Some(&MaterialState::Ready)
    );
}
