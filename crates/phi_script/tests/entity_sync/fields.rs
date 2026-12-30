use super::*;

fn named_entity(app: &App, name: &str) -> Entity {
    app.world
        .query::<Name>()
        .into_iter()
        .find(|(_, candidate)| candidate.0 == name)
        .unwrap()
        .0
}

/// Reads all the fields that scripts can change, in the order that `EntityChanger` changes them.
fn fields(app: &App, entity: Entity) -> Vec<f32> {
    let world = &app.world;
    let t2 = world.get_component::<Transform2D>(entity).unwrap();
    let s = world.get_component::<Sprite2D>(entity).unwrap();
    let t3 = world.get_component::<Transform3D>(entity).unwrap();
    let m = world.get_component::<Mesh3D>(entity).unwrap();
    let light = world.get_component::<PointLight>(entity).unwrap();
    let spot = world.get_component::<SpotLight>(entity).unwrap();

    let mut values = vec![t2.position.x, t2.position.y, t2.rotation];
    values.extend([t2.scale.x, t2.scale.y, t2.z]);
    values.extend(s.color.to_array());
    values.push(s.emissive);
    values.extend(t3.position.to_array());
    values.extend(t3.rotation.to_array());
    values.extend(t3.scale.to_array());
    values.extend(m.material.albedo.to_array());
    values.extend([m.material.metallic, m.material.roughness]);
    values.extend(m.material.emissive.to_array());
    values.push(m.material.emissive_strength);
    values.extend(light.color.to_array());
    values.extend([light.intensity, light.radius]);
    values.extend(spot.color.to_array());
    values.extend([
        spot.intensity,
        spot.range,
        spot.inner_angle,
        spot.outer_angle,
    ]);
    values.push(s.shape.as_u32() as f32);
    values.push(f32::from(s.visible));
    values.push(f32::from(s.image.is_some()));
    values.push(f32::from(s.region.is_some()));
    values.push(f32::from(s.filter == ImageFilter::Pixelated));
    let phi_scene::MeshSource3D::Shape(shape) = m.source else {
        panic!("expected a built-in shape");
    };
    values.push(shape as u8 as f32);
    values.push(f32::from(m.visible));
    values.push(f32::from(spot.shadows));
    let body_entity = named_entity(app, "Body");
    let character2d = named_entity(app, "Character2D");
    let character3d = named_entity(app, "Character3D");
    let body = world.get_component::<Body>(body_entity).unwrap();
    let collider3d = world.get_component::<Collider3D>(body_entity).unwrap();
    let collider2d = world.get_component::<Collider2D>(character2d).unwrap();
    values.extend([
        f32::from(body.kind == BodyKind::Kinematic),
        body.linear_damping,
        body.angular_damping,
        body.gravity_scale,
        f32::from(body.ccd),
        f32::from(body.lock_rotation),
    ]);
    values.extend(collider3d.offset.to_array());
    values.extend([
        collider3d.friction,
        collider3d.restitution,
        collider3d.density,
    ]);
    values.extend([
        f32::from(collider3d.sensor),
        f32::from(collider3d.contact_events),
    ]);
    let (sphere, radius) = match collider3d.shape {
        ColliderShape3D::Sphere { radius } => (1.0, radius),
        _ => (0.0, 0.0),
    };
    values.extend([
        sphere,
        radius,
        collider3d.layers.len() as f32,
        f32::from(collider3d.mask.is_some()),
    ]);
    values.extend(collider2d.offset.to_array());
    values.extend([
        collider2d.friction,
        collider2d.restitution,
        collider2d.density,
    ]);
    values.extend([
        f32::from(collider2d.sensor),
        f32::from(collider2d.contact_events),
    ]);
    let (polygon, point_x) = match &collider2d.shape {
        ColliderShape2D::Polygon { points } => (1.0, points[1].x),
        _ => (0.0, 0.0),
    };
    values.extend([
        polygon,
        point_x,
        collider2d.layers.len() as f32,
        f32::from(collider2d.mask.is_some()),
    ]);
    for character in [character2d, character3d] {
        let data = world.get_component::<CharacterBody>(character).unwrap();
        values.extend([
            data.floor_max_angle,
            data.floor_snap_length,
            data.safe_margin,
            data.max_step_height,
            data.min_step_width,
        ]);
    }
    values.push(f32::from(world.get_component::<Hidden>(entity).is_some()));
    values
}

#[test]
fn scripts_send_a_change_to_each_field() {
    let (mut app, entity) = start_with("entity_changer", "EntityChanger");
    let world = &mut app.world;
    let reader = MemoryReader::default();
    reader
        .insert(
            "assets/images/sheet.png",
            include_bytes!("../fixtures/sprite_regions/sheet.png").to_vec(),
        )
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    server.load::<Image>("assets/images/sheet.png").unwrap();
    server.poll();
    world.insert_resource(server);
    world.insert_component(
        entity,
        Sprite2D {
            shape: Shape2D::Ring,
            ..Default::default()
        },
    );
    world.insert_component(entity, Transform3D::default());
    world.insert_component(
        entity,
        Mesh3D::new(MeshShape3D::Cube, Material3D::default()),
    );
    world.insert_component(entity, PointLight::new(Color::WHITE, 1.0, 1.0));
    world.insert_component(
        entity,
        SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 6.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: true,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    let body = world.spawn();
    world.insert_component(body, Name("Body".to_owned()));
    world.insert_component(body, Transform3D::default());
    world.insert_component(body, Body::default());
    world.insert_component(body, Collider3D::default());
    let character2d = world.spawn();
    world.insert_component(character2d, Name("Character2D".to_owned()));
    world.insert_component(character2d, Transform2D::default());
    world.insert_component(character2d, Collider2D::default());
    world.insert_component(character2d, CharacterBody::default());
    let character3d = world.spawn();
    world.insert_component(character3d, Name("Character3D".to_owned()));
    world.insert_component(character3d, Transform3D::default());
    world.insert_component(character3d, Collider3D::default());
    world.insert_component(character3d, CharacterBody::default());
    app.step_frames(1, 1.0 / 60.0);
    expect_no_error(&app);

    let spawned3d = named_entity(&app, "Spawned3D");
    let spawned2d = named_entity(&app, "Spawned2D");
    assert_eq!(
        app.world
            .get_component::<Body>(spawned3d)
            .unwrap()
            .gravity_scale,
        2.0
    );
    assert_eq!(
        app.world
            .get_component::<Collider3D>(spawned3d)
            .unwrap()
            .shape,
        ColliderShape3D::Sphere { radius: 2.0 }
    );
    assert_eq!(
        app.world
            .get_component::<Collider2D>(spawned2d)
            .unwrap()
            .shape,
        ColliderShape2D::Circle { radius: 2.0 }
    );
    assert_eq!(
        app.world
            .get_component::<CharacterBody>(spawned2d)
            .unwrap()
            .floor_snap_length,
        0.25
    );

    // Only one field changes in each frame. Thus, a change to a different field cannot send it.
    let mut before = fields(&app, entity);
    for field in 0..before.len() {
        app.step_frames(1, 1.0 / 60.0);
        let after = fields(&app, entity);
        assert!(
            (after[field] - before[field]).abs() > 0.01,
            "Rust did not receive the change to field {field}"
        );
        before = after;
    }
    expect_no_error(&app);
}
