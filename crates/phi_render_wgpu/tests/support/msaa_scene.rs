use phi_core::{Color, Quat, Transform2D, Transform3D, Vec3, World};
use phi_render::{FrameDesc, Msaa};
use phi_scene::{
    Camera2D, Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D,
    PostProcessSettings, Shape2D, Sprite2D,
};
use phi_ui::{DrawLayer, ElementId, ShapeKind, UiColor, UiDrawList, UiRect, UiShape};

pub fn frame(msaa: Msaa) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(0.0, 0.0, 5.0),
        target: Vec3::ZERO,
        ..Default::default()
    });
    world.insert_resource(Camera2D {
        half_height: 3.0,
        clear: phi_scene::CameraClear::Color(Color::BLACK),
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_zenith: Color::BLACK,
        sky_horizon: Color::BLACK,
        sky_ambient: Color::BLACK,
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let cube = world.spawn();
    world.insert_component(
        cube,
        Transform3D::from_xyz(-1.0, 0.0, 0.0)
            .with_scale(Vec3::new(2.2, 0.18, 0.18))
            .with_rotation(Quat::from_rotation_z(0.43)),
    );
    world.insert_component(
        cube,
        Mesh3D::new(MeshShape3D::Cube, Material3D::emissive(Color::WHITE, 2.0)),
    );
    let sprite = world.spawn();
    world.insert_component(
        sprite,
        Transform2D::from_xy(2.2, 0.0)
            .with_scale(1.0, 0.18)
            .with_rotation(-0.43),
    );
    world.insert_component(
        sprite,
        Sprite2D {
            shape_half_size: 0.82,
            ..Sprite2D::new(Color::WHITE, 1.0, Shape2D::Quad)
        },
    );
    world.insert_resource(UiDrawList {
        layers: vec![DrawLayer {
            layer: ElementId(1),
            order: 0,
            bloom: false,
            graphics: vec![UiShape {
                kind: ShapeKind::Rect,
                rect: UiRect::new(8.0, 8.0, 72.0, 20.0),
                color: UiColor::hex(0xB2D6C3),
                corner_radius: 0.0,
            }
            .into()],
            texts: Vec::new(),
        }],
    });
    let mut frame = FrameDesc::extract(&world);
    frame.graphics.msaa = msaa;
    frame
}
