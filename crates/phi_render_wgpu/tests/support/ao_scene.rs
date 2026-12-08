use phi_core::{Color, Transform3D, Vec3, World};
use phi_render::FrameDesc;
use phi_scene::{
    Camera3D, DirectionalLight, Environment, Material3D, Mesh3D, MeshShape3D, PostProcessSettings,
};

pub fn frame() -> FrameDesc {
    let mut world = World::new();
    world.insert_resource(Camera3D {
        position: Vec3::new(4.0, 3.0, 5.0),
        target: Vec3::new(-0.5, 0.6, -0.5),
        ..Default::default()
    });
    world.insert_resource(DirectionalLight {
        intensity: 0.0,
        ..Default::default()
    });
    world.insert_resource(Environment {
        sky_ambient: Color::rgb(0.6, 0.6, 0.6),
        ground_ambient: Color::rgb(0.6, 0.6, 0.6),
        ..Default::default()
    });
    world.insert_resource(PostProcessSettings {
        bloom_enabled: false,
        ..Default::default()
    });
    for (position, scale) in [
        (Vec3::new(0.0, -0.1, 0.0), Vec3::new(5.0, 0.2, 5.0)),
        (Vec3::new(0.0, 1.5, -2.4), Vec3::new(5.0, 3.0, 0.2)),
        (Vec3::new(-2.4, 1.5, 0.0), Vec3::new(0.2, 3.0, 5.0)),
        (Vec3::new(-0.75, 0.5, -0.75), Vec3::ONE),
    ] {
        let entity = world.spawn();
        world.insert_component(
            entity,
            Transform3D::from_xyz(position.x, position.y, position.z).with_scale(scale),
        );
        world.insert_component(
            entity,
            Mesh3D::new(MeshShape3D::Cube, Material3D::pbr(Color::WHITE, 0.0, 0.8)),
        );
    }
    FrameDesc::extract(&world)
}
