//! The extract step: a small world in, the `FrameDesc` of its frame out.

use std::sync::Arc;

use phi_core::{App, Color, Entity, Quat, Time, Transform2D, Transform3D, Vec2, Vec3, World};
use phi_render::{
    Camera2DDesc, Camera3DDesc, FrameDesc, MeshInstanceDesc, PointLightDesc, SpriteDesc, SunDesc,
};
use phi_scene::{
    Camera2D, Camera3D, DirectionalLight, Environment, LayerMask, Material3D, Mesh3D, MeshShape3D,
    PointLight, PostProcessSettings, Shape2D, Sprite2D,
};
use phi_ui::{
    Element, ElementId, ElementProps, LayerProps, OwnerId, SizeToken, TextProps, TextSize, UiColor,
    UiDrawList, UiLayout, UiPlugin, UiTree, UiViewport,
};

#[test]
fn the_frame_has_the_cameras_the_environment_the_sun_the_post_process_and_the_time() {
    let camera_2d = Camera2D {
        position: Vec2::new(3.0, -2.0),
        half_height: 7.0,
        clear: phi_scene::CameraClear::Color(Color::rgb(0.1, 0.2, 0.3)),
        layers: Default::default(),
    };
    let camera_3d = Camera3D {
        position: Vec3::new(1.0, 2.0, 3.0),
        target: Vec3::new(0.0, 1.0, 0.0),
        up: Vec3::Y,
        fov_y_degrees: 50.0,
        near: 0.2,
        far: 300.0,
        layers: Default::default(),
    };
    let sun = DirectionalLight {
        direction: Vec3::new(0.0, -1.0, 0.0),
        color: Color::rgb(1.0, 0.9, 0.8),
        intensity: 3.5,
        shadows: true,
        shadow_depth_bias: 0.1,
        shadow_normal_bias: 2.0,
        shadow_caster_layers: phi_scene::LayerMask::ALL,
    };
    let environment = Environment {
        sky_zenith: Color::rgb(0.0, 0.1, 0.4),
        sky_horizon: Color::rgb(0.3, 0.2, 0.1),
        sky_ambient: Color::rgb(0.2, 0.2, 0.3),
        sky_horizon_glow: Color::rgb(0.2, 0.0, 0.1),
        ground_ambient: Color::rgb(0.05, 0.04, 0.03),
        fog_color: Color::rgba(0.4, 0.5, 0.6, 0.7),
        fog_density: 0.03,
        sky_light_intensity: 1.5,
        sky_light_rotation: 0.2,
        sky_turn: 0.7,
    };
    let post = PostProcessSettings {
        exposure: 1.4,
        bloom_enabled: false,
        ..Default::default()
    };
    let mut world = World::new();
    world.insert_resource(camera_2d);
    world.insert_resource(camera_3d);
    world.insert_resource(sun);
    world.insert_resource(environment);
    world.insert_resource(post);
    world.insert_resource(Time {
        elapsed: 2.5,
        ..Default::default()
    });

    let frame = FrameDesc::extract(&world);

    assert_eq!(
        frame.camera_2d,
        Camera2DDesc {
            layer_mask: Default::default(),
            position: camera_2d.position,
            half_height: camera_2d.half_height,
            clear: camera_2d.clear,
        }
    );
    assert_eq!(
        frame.camera_3d,
        Camera3DDesc {
            layer_mask: Default::default(),
            position: camera_3d.position,
            target: camera_3d.target,
            up: camera_3d.up,
            fov_y_degrees: camera_3d.fov_y_degrees,
            near: camera_3d.near,
            far: camera_3d.far,
        }
    );
    assert_eq!(frame.environment, environment);
    assert_eq!(
        frame.sun,
        SunDesc {
            direction: sun.direction,
            color: sun.color,
            intensity: sun.intensity,
            shadows: sun.shadows,
            shadow_depth_bias: sun.shadow_depth_bias,
            shadow_normal_bias: sun.shadow_normal_bias,
            shadow_caster_mask: LayerMask::ALL,
        }
    );
    assert_eq!(frame.post, post);
    assert_eq!(frame.time, 2.5);
}

#[test]
fn a_world_with_no_cameras_no_sun_no_environment_and_no_settings_gives_the_defaults_of_the_scene() {
    let frame = FrameDesc::extract(&World::new());

    let (camera_2d, camera_3d, sun) = (
        Camera2D::default(),
        Camera3D::default(),
        DirectionalLight::default(),
    );
    assert_eq!(frame.camera_2d.half_height, camera_2d.half_height);
    assert_eq!(frame.camera_3d.position, camera_3d.position);
    assert_eq!(frame.camera_2d.clear, camera_2d.clear);
    assert_eq!(
        frame.environment.sky_zenith,
        Environment::default().sky_zenith
    );
    assert_eq!(frame.sun.intensity, sun.intensity);
    assert_eq!(frame.post, PostProcessSettings::default());
    assert_eq!(frame.time, 0.0);
    assert!(frame.sprites.is_empty());
    assert!(frame.meshes.is_empty());
    assert!(frame.point_lights.is_empty());
    assert_eq!(frame.ui.draw_list, UiDrawList::default());
    assert!(frame.ui.texts.is_empty());
}

fn spawn_sprite(world: &mut World, transform: Option<Transform2D>, sprite: Sprite2D) -> Entity {
    let entity = world.spawn();
    world.insert_component(entity, sprite);
    if let Some(transform) = transform {
        world.insert_component(entity, transform);
    }
    entity
}

#[test]
fn the_frame_has_the_visible_sprites_with_a_position_from_the_lowest_z() {
    let mut world = World::new();
    let high = Transform2D {
        z: 2.0,
        ..Transform2D::from_xy(1.0, 2.0)
    };
    let low = Transform2D {
        z: -1.0,
        rotation: 0.5,
        ..Transform2D::from_xy(-4.0, 3.0).with_scale(2.0, 3.0)
    };
    const CYAN: Color = Color::rgb(0.08, 0.92, 1.0);
    let glow = Sprite2D::new(CYAN, 3.0, Shape2D::Circle);
    let plain = Sprite2D {
        shape: Shape2D::Diamond,
        ..Default::default()
    };
    let high_entity = spawn_sprite(&mut world, Some(high), glow);
    let low_entity = spawn_sprite(&mut world, Some(low), plain);
    spawn_sprite(
        &mut world,
        Some(Transform2D::default()),
        Sprite2D {
            visible: false,
            ..Default::default()
        },
    );
    spawn_sprite(&mut world, None, Sprite2D::default());

    let frame = FrameDesc::extract(&world);

    let desc = |entity, transform: Transform2D, sprite: Sprite2D| SpriteDesc {
        entity: Some(entity),
        layer_bit: 1,
        transform,
        shape: sprite.shape,
        color: sprite.color,
        emissive: sprite.emissive,
        image: sprite.image,
        region: sprite.region,
        filter: sprite.filter,
        shape_half_size: sprite.shape_half_size,
    };
    assert_eq!(
        frame.sprites,
        vec![desc(low_entity, low, plain), desc(high_entity, high, glow)]
    );
}

#[test]
fn sprites_at_the_same_z_follow_entity_id_order() {
    let mut world = World::new();
    let first = world.spawn();
    for id in 1_i16..=32 {
        spawn_sprite(
            &mut world,
            Some(Transform2D::from_xy(f32::from(id), 0.0)),
            Sprite2D::default(),
        );
    }
    assert!(world.despawn(first));
    spawn_sprite(
        &mut world,
        Some(Transform2D::from_xy(33.0, 0.0)),
        Sprite2D::default(),
    );

    let positions: Vec<_> = FrameDesc::extract(&world)
        .sprites
        .iter()
        .map(|sprite| sprite.transform.position.x)
        .collect();
    assert_eq!(positions, (1_i16..=33).map(f32::from).collect::<Vec<_>>());
}

#[test]
fn the_frame_has_the_visible_meshes_with_a_position() {
    let mut world = World::new();
    let transform = Transform3D {
        position: Vec3::new(1.0, 2.0, 3.0),
        rotation: Quat::from_rotation_y(0.7),
        scale: Vec3::new(2.0, 1.0, 0.5),
    };
    const MAGENTA: Color = Color::rgb(1.0, 0.12, 0.68);
    let mesh = Mesh3D::new(MeshShape3D::Cylinder, Material3D::emissive(MAGENTA, 2.0));
    let shown = world.spawn();
    world.insert_component(shown, transform);
    world.insert_component(shown, mesh);
    let hidden = world.spawn();
    world.insert_component(hidden, Transform3D::default());
    world.insert_component(
        hidden,
        Mesh3D {
            visible: false,
            ..mesh
        },
    );
    let nowhere = world.spawn();
    world.insert_component(nowhere, mesh);

    let frame = FrameDesc::extract(&world);

    assert_eq!(
        frame.meshes,
        vec![MeshInstanceDesc {
            entity: Some(shown),
            layer_bit: 1,
            mesh: phi_scene::MeshSource3D::Shape(MeshShape3D::Cylinder),
            transform: transform.matrix(),
            material: mesh.material,
            not_shadow_caster: false,
            not_shadow_receiver: false,
            skin: None,
        }]
    );
}

#[test]
fn the_frame_has_the_point_lights_with_a_position() {
    let mut world = World::new();
    let light = PointLight::new(Color::rgb(1.0, 0.6, 0.2), 4.0, 9.0);
    let placed = world.spawn();
    world.insert_component(placed, Transform3D::from_xyz(1.0, 2.0, 3.0));
    world.insert_component(placed, light);
    let nowhere = world.spawn();
    world.insert_component(nowhere, light);

    let frame = FrameDesc::extract(&world);

    assert_eq!(
        frame.point_lights,
        vec![PointLightDesc {
            position: Vec3::new(1.0, 2.0, 3.0),
            color: light.color,
            intensity: light.intensity,
            radius: light.radius,
            shadows: false,
            shadow_depth_bias: 0.08,
            shadow_normal_bias: 0.6,
            shadow_caster_mask: LayerMask::ALL,
        }]
    );
}

#[test]
fn the_frame_has_the_draw_list_and_shares_the_shaped_text_of_the_layout() {
    let mut app = App::new();
    app.add_plugin(UiPlugin);
    app.world.insert_resource(UiViewport::new(640, 360, 1.0));
    let tree = app
        .world
        .get_resource_mut::<UiTree>()
        .expect("the plugin adds the tree");
    let element = |parent: Option<u32>, props| Element {
        parent: parent.map(ElementId),
        owner: OwnerId(1),
        props,
    };
    tree.insert(
        ElementId(1),
        element(None, ElementProps::Layer(LayerProps::default())),
    )
    .expect("a layer is valid");
    let text = ElementProps::Text(TextProps {
        font: None,
        content: "HH".to_owned(),
        size: TextSize::Token(SizeToken::Body),
        color: UiColor::hex(0xF2EEE6),
        outline: None,
        emissive: 1.0,
    });
    tree.insert(ElementId(2), element(Some(1), text))
        .expect("a text is valid");
    app.tick(1.0 / 60.0);

    let frame = FrameDesc::extract(&app.world);

    let draw_list = app.world.get_resource::<UiDrawList>().expect("a draw list");
    assert_eq!(&frame.ui.draw_list, draw_list);
    let layout = app.world.get_resource::<UiLayout>().expect("a layout");
    let shaped = layout
        .text(ElementId(2))
        .expect("the layout shaped the text");
    assert_eq!(frame.ui.texts.len(), 1);
    let text = frame
        .ui
        .texts
        .get(&ElementId(2))
        .expect("the frame has the text");
    assert!(
        Arc::ptr_eq(text, shaped),
        "the frame has a copy of the text"
    );
}

#[test]
fn a_spot_cone_points_along_the_rotated_local_negative_z_axis() {
    let mut world = World::new();
    let entity = world.spawn();
    world.insert_component(
        entity,
        Transform3D::default().with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    world.insert_component(
        entity,
        phi_scene::SpotLight {
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: false,
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    let frame = FrameDesc::extract(&world);
    assert!(frame.spot_lights[0]
        .direction
        .abs_diff_eq(Vec3::NEG_Y, 1e-6));
}

#[test]
fn the_frame_draws_children_at_their_world_transforms() {
    use std::f32::consts::FRAC_PI_2;

    use phi_core::Mat4;
    use phi_scene::{set_parent, KeepTransform};

    let mut world = World::new();
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform2D {
            position: Vec2::new(3.0, 4.0),
            rotation: FRAC_PI_2,
            scale: Vec2::new(2.0, 3.0),
            z: 2.0,
        },
    );
    let parent_transform = Transform3D::from_xyz(3.0, 4.0, 5.0)
        .with_rotation(Quat::from_rotation_y(FRAC_PI_2))
        .with_scale(Vec3::new(2.0, 3.0, 4.0));
    world.insert_component(parent, parent_transform);

    let child = world.spawn();
    let child_transform =
        Transform3D::from_xyz(1.0, 0.0, 0.0).with_rotation(Quat::from_rotation_x(0.5));
    world.insert_component(child, child_transform);
    world.insert_component(
        child,
        Transform2D {
            z: 1.0,
            ..Transform2D::from_xy(1.0, 0.0)
        },
    );
    world.insert_component(child, Sprite2D::default());
    world.insert_component(child, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    world.insert_component(child, PointLight::new(Color::WHITE, 1.0, 8.0));
    world.insert_component(
        child,
        phi_scene::SpotLight {
            shadow_depth_bias: 0.02,
            shadow_normal_bias: 1.8,
            color: Color::WHITE,
            intensity: 1.0,
            range: 3.0,
            inner_angle: 0.25,
            outer_angle: 0.5,
            shadows: false,
            shadow_caster_layers: phi_scene::LayerMask::ALL,
        },
    );
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();
    spawn_sprite(
        &mut world,
        Some(Transform2D {
            z: 2.0,
            ..Transform2D::default()
        }),
        Sprite2D::default(),
    );

    let frame = FrameDesc::extract(&world);

    assert_eq!(frame.sprites[1].transform.z, 3.0);
    let sprite = frame.sprites[1].transform;
    assert!(sprite.position.abs_diff_eq(Vec2::new(3.0, 6.0), 1e-5));
    assert!(sprite.scale.abs_diff_eq(Vec2::new(2.0, 3.0), 1e-5));
    assert!((sprite.rotation - FRAC_PI_2).abs() < 1e-5);
    let expected: Mat4 = parent_transform.matrix() * child_transform.matrix();
    assert!(frame.meshes[0].transform.abs_diff_eq(expected, 1e-5));
    let position = Vec3::new(3.0, 4.0, 3.0);
    assert!(frame.point_lights[0].position.abs_diff_eq(position, 1e-5));
    assert!(frame.spot_lights[0].position.abs_diff_eq(position, 1e-5));
    assert!(frame.spot_lights[0]
        .direction
        .abs_diff_eq(expected.transform_vector3(Vec3::NEG_Z).normalize(), 1e-5,));
}

#[test]
fn a_spot_light_keeps_its_beam_when_its_own_scale_changes() {
    use std::f32::consts::FRAC_PI_2;

    use phi_scene::{set_parent, KeepTransform, SpotLight};

    let mut world = World::new();
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform3D::default().with_rotation(Quat::from_rotation_y(FRAC_PI_2)),
    );

    for (scale_z, parent) in [(-1.0, None), (0.0, Some(parent))] {
        let spot = world.spawn();
        world.insert_component(
            spot,
            Transform3D::default().with_scale(Vec3::new(1.0, 1.0, scale_z)),
        );
        world.insert_component(
            spot,
            SpotLight {
                shadow_depth_bias: 0.02,
                shadow_normal_bias: 1.8,
                color: Color::WHITE,
                intensity: 1.0,
                range: 3.0,
                inner_angle: 0.25,
                outer_angle: 0.5,
                shadows: false,
                shadow_caster_layers: phi_scene::LayerMask::ALL,
            },
        );
        set_parent(&mut world, spot, parent, KeepTransform::Local).unwrap();
        let frame = FrameDesc::extract(&world);
        let direction = if parent.is_some() {
            Vec3::NEG_X
        } else {
            Vec3::NEG_Z
        };
        assert!(
            frame
                .spot_lights
                .iter()
                .any(|light| light.direction.abs_diff_eq(direction, 1e-5)),
            "spot with local z scale {scale_z} must aim along {direction}"
        );
    }
}

#[test]
fn a_rotation_cannot_give_area_to_a_sprite_with_a_collapsed_parent() {
    use phi_scene::{set_parent, KeepTransform};

    let mut world = World::new();
    let parent = world.spawn();
    world.insert_component(
        parent,
        Transform2D {
            rotation: 0.5,
            scale: Vec2::new(0.0, 1.0),
            ..Default::default()
        },
    );
    let child = world.spawn();
    world.insert_component(
        child,
        Transform2D {
            rotation: 0.5,
            ..Default::default()
        },
    );
    world.insert_component(child, Sprite2D::default());
    set_parent(&mut world, child, Some(parent), KeepTransform::Local).unwrap();

    let frame = FrameDesc::extract(&world);
    let scale = frame.sprites[0].transform.scale;
    assert!(scale.is_finite());
    assert_eq!(scale.x * scale.y, 0.0, "the sprite keeps its zero area");
}

#[test]
fn several_rotations_cannot_give_area_to_a_sprite_with_a_collapsed_ancestor() {
    use phi_render::with_current_frame;
    use phi_scene::{set_parent, KeepTransform};

    let mut world = World::new();
    let mut parent = None;
    for (rotation, scale) in [
        (1.3, Vec2::new(0.0, 1.0)),
        (0.63, Vec2::ONE),
        (0.94, Vec2::ONE),
    ] {
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform2D {
                rotation,
                scale,
                ..Default::default()
            },
        );
        set_parent(&mut world, entity, parent, KeepTransform::Local).unwrap();
        parent = Some(entity);
    }
    world.insert_component(parent.unwrap(), Sprite2D::default());

    let fresh_scale = FrameDesc::extract(&world).sprites[0].transform.scale;
    let cached_scale = with_current_frame(&mut world, |frame, _| frame.sprites[0].transform.scale);
    assert_eq!(fresh_scale, cached_scale);
    assert_eq!(fresh_scale.x * fresh_scale.y, 0.0);
}

#[test]
fn the_frame_preserves_finite_sprite_scales_at_both_ends_of_the_range() {
    use phi_scene::{set_parent, KeepTransform};

    for scale in [2.0_f32.powi(-77), 2.0_f32.powi(64)] {
        let mut world = World::new();
        let root = world.spawn();
        world.insert_component(root, Transform2D::default().with_scale(scale, scale));
        world.insert_component(root, Sprite2D::default());
        let child = world.spawn();
        world.insert_component(child, Transform2D::default());
        world.insert_component(child, Sprite2D::default());
        set_parent(&mut world, child, Some(root), KeepTransform::Local).unwrap();

        let frame = FrameDesc::extract(&world);
        assert_eq!(frame.sprites.len(), 2);
        for sprite in frame.sprites {
            assert_eq!(sprite.transform.scale, Vec2::splat(scale));
        }
    }
}

#[test]
fn the_frame_has_the_sky_material_and_its_params() {
    let mut app = App::new();
    app.insert_resource(phi_asset::AssetServer::new(
        phi_asset::MemoryReader::default(),
    ))
    .add_plugin(phi_scene::ScenePlugin);
    let material = app
        .world
        .get_resource_mut::<phi_asset::AssetServer>()
        .unwrap()
        .load::<phi_scene::GameMaterial>("assets/materials/space-sky.mat")
        .unwrap();
    let sky = phi_scene::Sky {
        material: Some(material),
        params: Arc::new(
            [(
                "starDensity".to_owned(),
                phi_scene::MaterialParamValue::Number(2.into()),
            )]
            .into_iter()
            .collect(),
        ),
        light_file: None,
    };
    app.world.insert_resource(sky.clone());
    assert_eq!(FrameDesc::extract(&app.world).sky, sky);
}
