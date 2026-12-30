//! The parts of a physics rig: the body, the collider and the joint on each bone of the rig.

#[path = "gltf_fixture/animation.rs"]
mod animation;
#[path = "gltf_fixture/glb.rs"]
mod glb;
#[path = "gltf_fixture/rig.rs"]
mod rig;

use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState, MemoryReader};
use phi_core::{Entity, Name, Quat, Vec3, World};
use phi_scene::{
    apply_scene_command, export_scene, load_scene_into_world, rig_part_bones, spawn_model,
    spawn_prefab, Body, BodyKind, ChildOf, Collider3D, ColliderShape3D, CollisionLayerNames,
    GltfLoader, Joint, JointKind, JointPose, JointRest, Model, ModelInstanceNode, ModelPath,
    NewRig, PhysicsFields, PrefabDocument, PrefabInstanceNode, PrefabLibrary, PrefabRig,
    PrefabRigPart, RagdollsEnabled, RigPart, SceneCommand, SceneDocument,
};
use serde_json::{json, Value};

const MODEL: &str = "assets/models/rig.glb";
const PREFAB: &str = "prefabs/rig.pfb";
const VERSION: u32 = 24;
const HIPS_MASS: f32 = 2.0;
const HIPS_RADIUS: f32 = 0.1;

fn world() -> World {
    let reader = MemoryReader::default();
    let (root, bytes) = rig::rig();
    reader.insert(MODEL, glb::glb(root, bytes)).unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(GltfLoader);
    let handle = server.load::<Model>(MODEL).unwrap();
    server.poll();
    assert_eq!(server.handle_state(handle), Some(LoadState::Ready));
    let mut world = World::new();
    world.insert_resource(server);
    world.insert_resource(CollisionLayerNames::new(vec!["parts".into(), "world".into()]).unwrap());
    world.insert_resource(RagdollsEnabled);
    world
}

/// Hips has a sphere and no joint, Chest a box with an offset and a ball joint, and LeftArm a
/// capsule with a hinge. Spine between Hips and Chest has no part.
fn rig() -> Value {
    json!({
        "layers": ["parts"],
        "mask": ["world"],
        "parts": [
            {
                "bone": "Hips",
                "shape": { "sphere": { "radius": HIPS_RADIUS } },
                "mass": HIPS_MASS
            },
            {
                "bone": "Chest",
                "shape": { "box": { "half_extents": [0.2, 0.1, 0.1] } },
                "offset": [0, 0.05, 0],
                "mass": 4,
                "joint": { "kind": "ball", "swing_degrees": 40, "twist_degrees": [-35, 35] }
            },
            {
                "bone": "LeftArm",
                "shape": { "capsule": { "radius": 0.05, "height": 0.3 } },
                "mass": 1,
                "joint": { "kind": "hinge", "axis": [0, 0, 1], "limits_degrees": [-90, 10] }
            }
        ]
    })
}

fn model_node() -> Value {
    json!({ "name": "Body", "model": MODEL, "physics_rig": rig() })
}

fn scene() -> SceneDocument {
    serde_json::from_value(json!({ "version": VERSION, "entities": [model_node()] })).unwrap()
}

fn prefab() -> PrefabDocument {
    serde_json::from_value(json!({
        "version": VERSION,
        "root": { "name": "Enemy", "children": [model_node()] }
    }))
    .unwrap()
}

fn spawn(world: &mut World) -> Entity {
    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab())])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(world, &library, &instance, None).unwrap()
}

fn named(world: &World, name: &str) -> Entity {
    let names = world.query::<Name>();
    let found = names.into_iter().find(|(_, found)| found.0 == name);
    found.unwrap().0
}

fn part_body() -> Body {
    Body {
        kind: BodyKind::Kinematic,
        linear_damping: 0.4,
        angular_damping: 1.7,
        ..Body::default()
    }
}

fn part_collider(shape: ColliderShape3D, offset: Vec3) -> Collider3D {
    Collider3D {
        shape,
        offset,
        layers: vec!["parts".into()],
        mask: Some(vec!["world".into()]),
        ..Collider3D::default()
    }
}

/// Checks the parts of the model `Body`.
fn assert_parts(world: &World) {
    let model = named(world, "Body");
    assert_eq!(world.get_component::<NewRig>(model), Some(&NewRig));
    let hips = named(world, "Hips");
    assert_eq!(world.get_component::<Body>(hips), Some(&part_body()));
    assert_eq!(
        world.get_component::<Collider3D>(hips),
        Some(&part_collider(
            ColliderShape3D::Sphere {
                radius: HIPS_RADIUS
            },
            Vec3::ZERO,
        ))
    );
    assert!(world.get_component::<Joint>(hips).is_none());

    let chest = named(world, "Chest");
    assert_eq!(
        world.get_component::<Collider3D>(chest),
        Some(&part_collider(
            ColliderShape3D::Box {
                half_extents: Vec3::new(0.2, 0.1, 0.1)
            },
            Vec3::new(0.0, 0.05, 0.0),
        ))
    );
    assert_eq!(
        world.get_component::<Joint>(chest),
        Some(&Joint {
            enabled: true,
            anchor: Vec3::ZERO,
            kind: JointKind::Ball {
                axis: Vec3::Y,
                swing_degrees: Some(40.0),
                twist_degrees: Some([-35.0, 35.0]),
            },
        })
    );

    let arm = named(world, "LeftArm");
    let capsule = world
        .get_component::<Collider3D>(arm)
        .map(|collider| &collider.shape);
    assert!(
        matches!(capsule, Some(ColliderShape3D::Capsule { .. })),
        "{capsule:?}"
    );
    assert!(matches!(
        world.get_component::<Joint>(arm).map(|joint| joint.kind),
        Some(JointKind::Hinge { .. })
    ));

    // The rest of a joint is the pose of the model in the space of the part above.
    for (part, above, position) in [
        (chest, hips, Vec3::new(0.0, 0.6, 0.0)),
        (arm, chest, Vec3::new(0.4, 0.0, 0.0)),
    ] {
        let rest = world.get_component::<JointRest>(part).copied();
        let Some(JointRest {
            pose:
                JointPose::In3D {
                    position: found,
                    rotation,
                },
            body: Some(body),
        }) = rest
        else {
            panic!("no 3D rest: {rest:?}");
        };
        assert_eq!(body, above);
        assert!(found.abs_diff_eq(position, 1e-5), "{found}");
        assert!(rotation.abs_diff_eq(Quat::IDENTITY, 1e-5), "{rotation}");
    }

    for (part, mass) in [(hips, HIPS_MASS), (chest, 4.0), (arm, 1.0)] {
        assert_eq!(
            world.get_component::<RigPart>(part),
            Some(&RigPart { model, mass })
        );
    }
    for bone in ["Armature", "Spine", "LeftForeArm", "LeftUpLeg"] {
        let bone = named(world, bone);
        assert!(world.get_component::<Body>(bone).is_none());
        assert!(world.get_component::<Collider3D>(bone).is_none());
        assert!(world.get_component::<RigPart>(bone).is_none());
    }
}

#[test]
fn a_rig_with_no_parts_is_no_new_rig() {
    let mut world = world();
    let mut node = model_node();
    node["physics_rig"]["parts"] = json!([]);
    let scene = json!({ "version": VERSION, "entities": [node] });
    load_scene_into_world(&mut world, &serde_json::from_value(scene).unwrap()).unwrap();
    assert!(world.query::<NewRig>().is_empty());
}

#[test]
fn a_scene_a_prefab_and_spawn_model_give_each_part_its_body_collider_and_joint() {
    let mut world = world();
    load_scene_into_world(&mut world, &scene()).unwrap();
    assert_parts(&world);

    let mut world = self::world();
    spawn(&mut world);
    assert_parts(&world);

    let mut world = self::world();
    let instance: ModelInstanceNode = serde_json::from_value(model_node()).unwrap();
    spawn_model(&mut world, &instance, None).unwrap();
    assert_parts(&world);
}

#[test]
fn the_expanded_nodes_of_a_prefab_have_the_part_data_of_the_spawn() {
    let mut world = world();
    let expanded = prefab().expanded_nodes(&mut world).unwrap();
    spawn(&mut world);
    for bone in ["Hips", "Chest", "LeftArm", "Spine"] {
        let node = expanded
            .iter()
            .find(|node| node.entity.name.as_deref() == Some(bone))
            .unwrap();
        let entity = named(&world, bone);
        assert_eq!(
            node.entity.body.as_ref(),
            world.get_component::<Body>(entity),
            "{bone}"
        );
        assert_eq!(
            node.entity.collider3d.as_ref(),
            world.get_component::<Collider3D>(entity),
            "{bone}"
        );
        assert_eq!(
            node.entity.joint.is_some(),
            world.get_component::<Joint>(entity).is_some(),
            "{bone}"
        );
    }
}

#[test]
fn a_command_cannot_change_the_physics_of_a_part() {
    let mut world = world();
    load_scene_into_world(&mut world, &scene()).unwrap();
    let hips = named(&world, "Hips");
    let id = hips.to_u64();
    let refusal = |field: &str| {
        format!(
            "entity {id}.{field}: entity {id} is the part Hips of a physics rig. Change the \
             physics_rig field of its model."
        )
    };
    let commands = [
        (
            "body",
            SceneCommand::SetBody {
                id,
                body: Some(Body::default()),
            },
        ),
        ("body", SceneCommand::SetBody { id, body: None }),
        (
            "collider3d",
            SceneCommand::SetCollider3D {
                id,
                collider: Some(Collider3D::default()),
            },
        ),
        (
            "collider3d",
            SceneCommand::SetCollider3D { id, collider: None },
        ),
        (
            "body",
            SceneCommand::SetPhysics {
                id,
                fields: Box::new(PhysicsFields {
                    body: Some(Body::default()),
                    ..PhysicsFields::default()
                }),
            },
        ),
        (
            "collider3d",
            SceneCommand::SetPhysics {
                id,
                fields: Box::new(PhysicsFields {
                    collider3d: Some(Box::default()),
                    ..PhysicsFields::default()
                }),
            },
        ),
    ];
    for (field, command) in commands {
        let error = apply_scene_command(&mut world, command).unwrap_err();
        assert_eq!(error.to_string(), refusal(field));
    }
    assert_eq!(world.get_component::<Body>(hips), Some(&part_body()));
    let same = SceneCommand::SetBody {
        id,
        body: Some(part_body()),
    };
    apply_scene_command(&mut world, same).expect("the same value is no change");
    assert_eq!(
        world.get_component::<Collider3D>(hips).unwrap().shape,
        ColliderShape3D::Sphere {
            radius: HIPS_RADIUS
        }
    );

    let spine = named(&world, "Spine").to_u64();
    let body = Some(Body::default());
    let error =
        apply_scene_command(&mut world, SceneCommand::SetBody { id: spine, body }).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "entity {spine}.body: the scene file cannot keep the physics of a model. Use an \
             entity above the model or an entity on one of its bones"
        )
    );
}

#[test]
fn a_command_cannot_change_the_joint_of_a_part() {
    let mut world = world();
    load_scene_into_world(&mut world, &scene()).unwrap();
    let id = named(&world, "Chest").to_u64();
    let ball = json!({
        "kind": "ball", "anchor": [0, 0, 0], "axis": [0, 1, 0], "swing_degrees": 40,
        "twist_degrees": [-35, 35]
    });
    let mut run = |command: &str, joint: Value| {
        let command = match command {
            "set_joint" => json!({ "type": command, "id": id, "joint": joint }),
            _ => json!({ "type": command, "id": id, "fields": { "joint": joint } }),
        };
        let command: SceneCommand = serde_json::from_value(command).unwrap();
        apply_scene_command(&mut world, command).map_err(|error| error.to_string())
    };
    let refusal = format!(
        "entity {id}.joint: entity {id} is the part Chest of a physics rig. Change the \
         physics_rig field of its model."
    );
    let rest = json!({ "position": [0, 9, 0], "rotation": [0, 0, 0, 1] });
    for command in ["set_joint", "set_physics"] {
        run(command, ball.clone()).expect("the same value is no change");
        for (field, value) in [
            ("enabled", json!(false)),
            ("swing_degrees", json!(90)),
            ("rest", rest.clone()),
            // The rig error comes before the error of a wrong value.
            ("swing_degrees", json!(500)),
            ("axis", json!([1])),
        ] {
            let mut joint = ball.clone();
            joint[field] = value;
            assert_eq!(run(command, joint).unwrap_err(), refusal, "{field}");
        }
    }
    assert_eq!(run("set_joint", Value::Null).unwrap_err(), refusal);

    let hips = named(&world, "Hips").to_u64();
    let command = json!({ "type": "set_joint", "id": hips, "joint": { "kind": "fixed" } });
    let command: SceneCommand = serde_json::from_value(command).unwrap();
    let error = apply_scene_command(&mut world, command).unwrap_err();
    assert!(error.to_string().contains("is the part Hips"), "{error}");
    assert_parts(&world);
}

#[test]
fn the_export_has_the_rig_and_no_component_of_a_part() {
    let mut world = world();
    load_scene_into_world(&mut world, &scene()).unwrap();
    let exported = serde_json::to_value(export_scene(&world).unwrap()).unwrap();
    let mut expected = rig();
    expected["linear_damping"] = json!(0.4);
    expected["angular_damping"] = json!(1.7);
    let entities = exported["entities"].as_array().unwrap();
    assert_eq!(entities.len(), 1, "{exported}");
    let model: Value = serde_json::from_str(&entities[0].to_string()).unwrap();
    let rig: Value = serde_json::from_str(&model["physics_rig"].to_string()).unwrap();
    let expected: Value = serde_json::from_str(&expected.to_string()).unwrap();
    assert_eq!(rig["parts"].as_array().unwrap().len(), 3);
    assert_eq!(rig["layers"], expected["layers"]);
    for field in ["body", "collider3d", "joint", "children"] {
        assert!(model.get(field).is_none(), "{field} in {model}");
    }
}

#[test]
fn a_part_goes_on_the_first_bone_with_its_name_in_depth_first_order() {
    let rig = json!({
        "layers": ["parts"],
        "mask": [],
        "parts": [{ "bone": "Spine", "shape": { "sphere": { "radius": 0.1 } }, "mass": 1 }]
    });
    let node = json!({ "name": "Body", "model": MODEL, "physics_rig": rig });
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": VERSION,
        "root": { "name": "Enemy", "children": [node] }
    }))
    .unwrap();
    let mut world = world();
    let expanded = prefab.expanded_nodes(&mut world).unwrap();
    let spines: Vec<bool> = expanded
        .iter()
        .filter(|node| node.entity.name.as_deref() == Some("Spine"))
        .map(|node| node.entity.body.is_some())
        .collect();
    assert_eq!(spines, [true, false]);

    let library = PrefabLibrary::new(BTreeMap::from([(PREFAB.to_owned(), prefab)])).unwrap();
    let instance: PrefabInstanceNode = serde_json::from_value(json!({ "prefab": PREFAB })).unwrap();
    spawn_prefab(&mut world, &library, &instance, None).unwrap();
    let hips = named(&world, "Hips");
    let spines: Vec<(bool, bool)> = world
        .query::<Name>()
        .into_iter()
        .filter(|(_, name)| name.0 == "Spine")
        .map(|(entity, _)| {
            let parent = world.get_component::<ChildOf>(entity).map(ChildOf::parent);
            let below_hips = parent == Some(hips);
            (below_hips, world.get_component::<RigPart>(entity).is_some())
        })
        .collect();
    assert!(spines.contains(&(true, true)), "{spines:?}");
    assert!(spines.contains(&(false, false)), "{spines:?}");
}

#[test]
fn the_model_node_of_a_prefab_lists_the_parts_of_the_spawned_rig() {
    let mut world = world();
    let expanded = prefab().expanded_nodes(&mut world).unwrap();
    let index = |name: &str| {
        expanded
            .iter()
            .position(|node| node.entity.name.as_deref() == Some(name))
            .unwrap()
    };
    let part = |bone: &str, above: Option<usize>| PrefabRigPart {
        node: index(bone),
        bone: bone.to_owned(),
        above,
    };
    let parts = vec![
        part("Hips", None),
        part("Chest", Some(0)),
        part("LeftArm", Some(1)),
    ];
    // The cloth plugin is off, so the scripts give its error for a piece.
    let rig = PrefabRig {
        model: ModelPath::new(MODEL).unwrap(),
        parts,
        cloth: None,
    };
    assert_eq!(expanded[index("Body")].rig, Some(rig));
    assert!(expanded
        .iter()
        .enumerate()
        .all(|(node, found)| node == index("Body") || found.rig.is_none()));
    spawn(&mut world);
    let bones: Vec<&str> = rig_part_bones(&world, named(&world, "Body"))
        .into_iter()
        .map(|(_, bone)| bone)
        .collect();
    assert_eq!(bones, ["Hips", "Chest", "LeftArm"]);
}

#[test]
fn the_rig_of_a_prefab_names_the_part_nodes_after_a_bone_attachment_moves_the_nodes() {
    let mut world = world();
    let prefab: PrefabDocument = serde_json::from_value(json!({
        "version": VERSION,
        "root": { "name": "Enemy", "children": [
            { "name": "Mount", "bone_attachment": { "model": "Body", "bone": "Chest" } },
            model_node()
        ] }
    }))
    .unwrap();
    let expanded = prefab.expanded_nodes(&mut world).unwrap();
    let name = |index: usize| expanded[index].entity.name.as_deref();
    let mount = (0..expanded.len())
        .find(|&i| name(i) == Some("Mount"))
        .unwrap();
    assert_eq!(expanded[mount].parent_index.and_then(name), Some("Chest"));
    let rig = expanded.iter().find_map(|node| node.rig.as_ref()).unwrap();
    let parts: Vec<(Option<&str>, &str, Option<usize>)> = rig
        .parts
        .iter()
        .map(|part| (name(part.node), part.bone.as_str(), part.above))
        .collect();
    assert_eq!(
        parts,
        [
            (Some("Hips"), "Hips", None),
            (Some("Chest"), "Chest", Some(0)),
            (Some("LeftArm"), "LeftArm", Some(1))
        ]
    );
}
