use phi_asset::AssetServer;
use phi_core::Color;
use phi_scene::{Camera2D, Sprite2D};
use phi_scene::{Image, ImageFilter, ImageRegion, Shape2D};

use super::*;
use crate::wire_sprite2d::WireImageRegion;
use crate::wire_texture_link::WireTextureLink;
use phi_scene::TextureFileLink;

#[test]
fn a_script_color_update_keeps_the_image_and_rejects_non_quad_shapes() {
    let mut world = World::new();
    let mut server = AssetServer::default();
    let handle = server.load::<Image>("assets/images/test.png").unwrap();
    world.insert_resource(server);
    let entity = world.spawn();
    let region = ImageRegion {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
    world.insert_component(
        entity,
        Sprite2D {
            image: Some(phi_scene::TextureLink::Image(handle)),
            region: Some(region),
            filter: ImageFilter::Pixelated,
            ..Default::default()
        },
    );
    let wire = WireSprite2D {
        color: [0.5, 0.7, 0.8, 1.0],
        emissive: 1.0,
        shape: Shape2D::Quad,
        visible: true,
        image: Some(WireTextureLink::Link(TextureFileLink::Image(
            "assets/images/test.png".to_owned(),
        ))),
        region: Some(WireImageRegion::Valid(region)),
        filter: ImageFilter::Pixelated,
        shape_half_size: 1.0,
    };
    EntityWrite {
        render: WireRenderData {
            sprite2d: Some(wire),
            ..Default::default()
        },
        ..Default::default()
    }
    .apply(&mut world, entity, 1)
    .unwrap();
    let before = *world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(before.image, Some(phi_scene::TextureLink::Image(handle)));
    assert_eq!(before.region, Some(region));
    assert_eq!(before.filter, ImageFilter::Pixelated);
    assert_eq!(before.color, Color::rgba(0.5, 0.7, 0.8, 1.0));

    let invalid = WireSprite2D {
        color: before.color.to_array(),
        emissive: before.emissive,
        shape: Shape2D::Circle,
        visible: before.visible,
        image: Some(WireTextureLink::Link(TextureFileLink::Image(
            "assets/images/test.png".to_owned(),
        ))),
        region: Some(WireImageRegion::Valid(region)),
        filter: ImageFilter::Pixelated,
        shape_half_size: 1.0,
    };
    let error = EntityWrite {
        render: WireRenderData {
            sprite2d: Some(invalid),
            ..Default::default()
        },
        ..Default::default()
    }
    .apply(&mut world, entity, 1)
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("quad") && error.contains(&entity.to_u64().to_string()),
        "{error}"
    );
    assert_eq!(*world.get_component::<Sprite2D>(entity).unwrap(), before);
}

#[test]
fn invalid_sprite_commands_leave_the_sprite_and_apply_later_commands() {
    use phi_asset::MemoryReader;
    use phi_scene::ImageLoader;
    use serde_json::json;

    const PATH: &str = "assets/images/sheet.png";
    let reader = MemoryReader::default();
    reader
        .insert(
            PATH,
            include_bytes!("../tests/fixtures/sprite_regions/sheet.png").to_vec(),
        )
        .unwrap();
    let mut server = AssetServer::new(reader);
    server.add_loader(ImageLoader);
    let handle = server.load::<Image>(PATH).unwrap();
    server.poll();
    let mut world = World::new();
    world.insert_resource(server);
    let entity = world.spawn();
    let before = Sprite2D {
        image: Some(phi_scene::TextureLink::Image(handle)),
        ..Default::default()
    };
    world.insert_component(entity, before);
    let mut js_to_world = HashMap::from([(1, entity)]);
    let mut world_to_js = EntityHashMap::from_iter([(entity, 1)]);
    let valid = json!({
        "color": [1, 1, 1, 1], "emissive": 1, "shape": "quad", "visible": true,
        "image": PATH, "region": {"x": 0, "y": 0, "width": 2, "height": 2}, "filter": "pixelated"
    });
    for (index, (field, value, expected)) in [
        (
            "image",
            json!("assets/sounds/step.wav"),
            "assets/sounds/step.wav",
        ),
        (
            "region",
            json!({"x": 3, "y": 0, "width": 2, "height": 2}),
            "outside image",
        ),
        (
            "region",
            json!({"x": 0, "y": 0, "width": 0, "height": 2}),
            "positive",
        ),
        (
            "region",
            json!({"x": -1, "y": 0, "width": 2, "height": 2}),
            "region",
        ),
        ("shape", json!("circle"), "quad"),
        ("image", json!("assets/images/unloaded.png"), "not ready"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut sprite = valid.clone();
        sprite[field] = value;
        let command: RuntimeCommand = serde_json::from_value(json!({
            "op": "sync_entity", "id": 1, "sprite2d": sprite
        }))
        .unwrap();
        let errors = apply_runtime_commands(
            &mut world,
            &mut js_to_world,
            &mut world_to_js,
            &mut Vec::new(),
            crate::bridge::CommandEffects {
                ui: &mut ScriptUi::default(),
                transforms: &mut crate::transform_sync::TransformSync::default(),
                sounds: &mut crate::script_sounds::ScriptSounds::default(),
            },
            vec![
                command,
                RuntimeCommand::SetCamera2d {
                    x: index as f32,
                    y: 1.0,
                    half_height: None,
                    layers: None,
                },
            ],
        );
        assert_eq!(errors.len(), 1, "{field}");
        assert!(errors[0].to_string().contains(expected), "{}", errors[0]);
        assert_eq!(*world.get_component::<Sprite2D>(entity).unwrap(), before);
        assert_eq!(
            world.get_resource::<Camera2D>().unwrap().position.x,
            index as f32
        );
    }
}
