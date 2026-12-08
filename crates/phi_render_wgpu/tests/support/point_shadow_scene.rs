use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PointLight,
    PostProcessSettings,
};

pub fn frame(shadows: bool) -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(2.5, 7.0, 8.0),
        target: Vec3::ZERO,
        fov_y_degrees: 56.0,
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::rgb(0.06, 0.06, 0.06),
        ground_ambient: Color::BLACK,
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    let plane = world.spawn();
    world.insert_component(
        plane,
        Transform3D::default().with_scale(Vec3::new(12.0, 1.0, 12.0)),
    );
    world.insert_component(
        plane,
        Mesh3D::new(MeshShape3D::Plane, Material3D::default()),
    );
    let cube = world.spawn();
    world.insert_component(
        cube,
        Transform3D::from_xyz(0.0, 0.8, 0.0).with_uniform_scale(1.6),
    );
    world.insert_component(cube, Mesh3D::new(MeshShape3D::Cube, Material3D::default()));
    let lamp = world.spawn();
    world.insert_component(lamp, Transform3D::from_xyz(-2.5, 3.2, 1.0));
    world.insert_component(
        lamp,
        PointLight {
            shadows,
            ..PointLight::new(Color::WHITE, 24.0, 12.0)
        },
    );
    FrameDesc::extract(&world)
}
