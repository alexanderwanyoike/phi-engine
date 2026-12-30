use phi_core::{Name, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, PointLight, PrefabDocument,
    SceneCommand, SceneDocument, SetComponentsArgs, ViewLayerNames, ViewLayerSelection,
};
use serde_json::{json, Value};

const FITTINGS: &str = "lamp_fittings";

fn colour() -> Value {
    json!({"r": 1.0, "g": 0.8, "b": 0.5, "a": 1.0})
}

fn point_light(layers: Value) -> Value {
    json!({"color": colour(), "intensity": 8.0, "radius": 6.0, "shadows": true,
           "shadow_caster_layers": layers})
}

fn spot_light(layers: Value) -> Value {
    json!({"color": colour(), "intensity": 8.0, "range": 9.0, "inner_angle": 0.3,
           "outer_angle": 0.6, "shadows": true, "shadow_caster_layers": layers})
}

fn scene(version: u32, layers: &Value) -> Value {
    json!({
        "version": version,
        "directional_light": {"direction": [0.0, -1.0, 0.0], "color": colour(),
                              "intensity": 1.0, "shadows": true,
                              "shadow_caster_layers": layers},
        "entities": [
            {"name": "Lamp", "transform3d": {"position": [0, 2, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
             "point_light": point_light(layers.clone())},
            {"name": "Torch", "transform3d": {"position": [1, 2, 0], "rotation": [0, 0, 0, 1], "scale": [1, 1, 1]},
             "spot_light": spot_light(layers.clone())}
        ]
    })
}

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(ViewLayerNames::new(vec![FITTINGS.to_owned()]).unwrap());
    world
}

fn load(world: &mut World, scene: Value) -> Result<(), String> {
    let doc: SceneDocument = serde_json::from_value(scene).map_err(|error| error.to_string())?;
    load_scene_into_world(world, &doc)
        .map(drop)
        .map_err(|error| error.to_string())
}

fn exported(world: &World) -> Value {
    serde_json::to_value(export_scene(world).unwrap()).unwrap()
}

#[test]
fn each_light_keeps_its_shadow_caster_layers_through_load_and_export() {
    for layers in [json!(["default"]), json!([FITTINGS]), json!([])] {
        let mut world = world();
        load(&mut world, scene(24, &layers)).unwrap();
        let file = exported(&world);
        assert_eq!(file["directional_light"]["shadow_caster_layers"], layers);
        assert_eq!(
            file["entities"][0]["point_light"]["shadow_caster_layers"],
            layers
        );
        assert_eq!(
            file["entities"][1]["spot_light"]["shadow_caster_layers"],
            layers
        );
    }
}

#[test]
fn all_layers_is_the_default_and_is_not_written() {
    let mut world = world();
    load(&mut world, scene(24, &json!("all"))).unwrap();
    let file = exported(&world);
    assert!(file["directional_light"]
        .get("shadow_caster_layers")
        .is_none());
    assert!(file["entities"][0]["point_light"]
        .get("shadow_caster_layers")
        .is_none());
    assert!(file["entities"][1]["spot_light"]
        .get("shadow_caster_layers")
        .is_none());
}

#[test]
fn an_unknown_layer_name_gives_the_path_of_the_light() {
    let mut scene = scene(24, &json!("all"));
    scene["entities"][0]["point_light"]["shadow_caster_layers"] = json!(["fitings"]);
    let error = load(&mut world(), scene).unwrap_err();
    assert!(
        error.contains(
            "entity \"Lamp\" at entities[0].point_light.shadow_caster_layers: unknown view layer \"fitings\""
        ),
        "{error}"
    );

    let mut scene = self::scene(24, &json!("all"));
    scene["entities"][1]["spot_light"]["shadow_caster_layers"] = json!(["fitings"]);
    let error = load(&mut world(), scene).unwrap_err();
    assert!(
        error.contains("entity \"Torch\" at entities[1].spot_light.shadow_caster_layers"),
        "{error}"
    );

    let mut scene = self::scene(24, &json!("all"));
    scene["directional_light"]["shadow_caster_layers"] = json!(["fitings"]);
    let error = load(&mut world(), scene).unwrap_err();
    assert!(
        error.contains("directional_light.shadow_caster_layers: unknown view layer"),
        "{error}"
    );
}

#[test]
fn shadow_caster_layers_below_version_24_is_a_version_error() {
    let error = load(&mut world(), scene(23, &json!(["default"]))).unwrap_err();
    assert_eq!(
        error,
        "directional_light.shadow_caster_layers: shadow_caster_layers needs scene version 24"
    );
    let mut scene = scene(23, &json!(["default"]));
    scene["directional_light"]
        .as_object_mut()
        .unwrap()
        .remove("shadow_caster_layers");
    let error = load(&mut world(), scene).unwrap_err();
    assert_eq!(
        error,
        "entities[0].point_light.shadow_caster_layers: shadow_caster_layers needs scene version 24"
    );
    let error = serde_json::from_value::<PrefabDocument>(json!({
        "version": 23,
        "root": {"name": "Lamp", "children": [
            {"name": "Torch", "spot_light": spot_light(json!(["default"]))}
        ]}
    }))
    .unwrap_err()
    .to_string();
    assert_eq!(
        error,
        "root.children[0].spot_light.shadow_caster_layers: shadow_caster_layers needs prefab version 24"
    );
}

#[test]
fn a_live_command_with_an_unknown_layer_name_changes_nothing() {
    let mut world = world();
    load(&mut world, scene(24, &json!(["default"]))).unwrap();
    let before = exported(&world);
    let id = |name: &str| {
        world
            .query::<Name>()
            .into_iter()
            .find(|(_, entity_name)| entity_name.0 == name)
            .unwrap()
            .0
            .to_u64()
    };
    let (lamp, torch) = (id("Lamp"), id("Torch"));
    let commands = [
        SceneCommand::SetComponents(SetComponentsArgs {
            id: lamp,
            components: serde_json::from_value(json!([
                {"name": "Renamed"},
                {"point_light": point_light(json!(["missing"]))}
            ]))
            .unwrap(),
        }),
        SceneCommand::SetSpotLight(
            serde_json::from_value(json!({"id": torch, "position": [5, 5, 5],
                                          "light": spot_light(json!(["missing"]))}))
            .unwrap(),
        ),
        SceneCommand::SpawnSpotLight(
            serde_json::from_value(json!({"name": "New",
                                          "light": spot_light(json!(["missing"]))}))
            .unwrap(),
        ),
    ];
    for command in commands {
        let error = apply_scene_command(&mut world, command)
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown view layer \"missing\""), "{error}");
    }
    assert_eq!(exported(&world), before);
}

fn lamp_prefab(layers: Value) -> phi_scene::PrefabLibrary {
    let prefab = json!({
        "version": 24,
        "root": {"name": "Lamp", "point_light": point_light(layers)}
    });
    phi_scene::PrefabLibrary::new(std::collections::BTreeMap::from([(
        "prefabs/lamp.pfb".to_owned(),
        serde_json::from_value(prefab).unwrap(),
    )]))
    .unwrap()
}

fn placed_lamp(world: &mut World, props: Value) -> Result<(), String> {
    load(
        world,
        json!({"version": 24, "entities": [{"prefab": "prefabs/lamp.pfb", "props": props}]}),
    )
}

#[test]
fn a_prefab_placement_can_set_the_shadow_caster_layers_of_its_light() {
    let mut world = world();
    world.insert_resource(lamp_prefab(json!("all")));
    placed_lamp(
        &mut world,
        json!({"PointLight": {"shadow_caster_layers": [FITTINGS]}}),
    )
    .unwrap();
    let names = ViewLayerNames::new(vec![FITTINGS.to_owned()]).unwrap();
    let fittings = names
        .mask(&ViewLayerSelection::Names(vec![FITTINGS.to_owned()]))
        .unwrap();
    let lights: Vec<_> = world.query::<PointLight>().into_iter().collect();
    assert_eq!(lights.len(), 1);
    assert_eq!(lights[0].1.shadow_caster_layers, fittings);
}

#[test]
fn an_unknown_layer_name_in_a_prefab_or_its_placement_is_a_load_error() {
    let mut world = world();
    world.insert_resource(lamp_prefab(json!(["fitings"])));
    let error = placed_lamp(&mut world, json!({})).unwrap_err();
    assert!(
        error.contains("root.point_light.shadow_caster_layers: unknown view layer \"fitings\""),
        "{error}"
    );

    let mut world = self::world();
    world.insert_resource(lamp_prefab(json!(["default"])));
    let error = placed_lamp(
        &mut world,
        json!({"PointLight": {"shadow_caster_layers": ["fitings"]}}),
    )
    .unwrap_err();
    assert!(
        error.contains("point_light.shadow_caster_layers: unknown view layer \"fitings\""),
        "{error}"
    );
}

#[test]
fn a_single_layer_name_is_not_a_list_of_shadow_caster_layers() {
    let error = load(&mut world(), scene(24, &json!(FITTINGS))).unwrap_err();
    assert!(
        error.contains("layers must be \"all\" or a list of view layer names")
            && !error.contains("camera"),
        "{error}"
    );
}

#[test]
fn shadow_caster_layers_in_the_props_of_a_version_23_placement_is_a_version_error() {
    for component in ["PointLight", "SpotLight"] {
        let mut world = world();
        world.insert_resource(lamp_prefab(json!("all")));
        let error = load(
            &mut world,
            json!({"version": 23, "entities": [{"prefab": "prefabs/lamp.pfb", "props": {
                component: {"shadow_caster_layers": ["default"]}
            }}]}),
        )
        .unwrap_err();
        assert_eq!(
            error,
            format!(
                "entities[0].props.{component}.shadow_caster_layers: shadow_caster_layers needs scene version 24"
            )
        );
    }
}
