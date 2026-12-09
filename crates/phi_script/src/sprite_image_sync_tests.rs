use phi_asset::AssetServer;
use phi_scene::{Image, ImageFilter, ImageRegion, Shape2D};

use super::*;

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
            image: Some(handle),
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
        image: Some("assets/images/test.png".to_owned()),
        region: Some(region),
        filter: ImageFilter::Pixelated,
    };
    apply_entity_components(&mut world, entity, None, Some(wire), None, None, None).unwrap();
    let before = *world.get_component::<Sprite2D>(entity).unwrap();
    assert_eq!(before.image, Some(handle));
    assert_eq!(before.region, Some(region));
    assert_eq!(before.filter, ImageFilter::Pixelated);
    assert_eq!(before.color, Color::rgba(0.5, 0.7, 0.8, 1.0));

    let invalid = WireSprite2D {
        color: before.color.to_array(),
        emissive: before.emissive,
        shape: Shape2D::Circle,
        visible: before.visible,
        image: Some("assets/images/test.png".to_owned()),
        region: Some(region),
        filter: ImageFilter::Pixelated,
    };
    let error = apply_entity_components(&mut world, entity, None, Some(invalid), None, None, None)
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("quad") && error.contains(&entity.to_u64().to_string()),
        "{error}"
    );
    assert_eq!(*world.get_component::<Sprite2D>(entity).unwrap(), before);
}
