use phi_core::{Color, Mat4, Vec3, World};
use phi_render::{FrameDesc, MeshInstanceDesc};
use phi_scene::{Material3D, MeshShape3D};

pub fn frame() -> FrameDesc {
    let mut frame = FrameDesc::extract(&World::new());
    frame.camera_3d.position = Vec3::new(2.0, 3.0, 4.0);
    frame.camera_3d.target = Vec3::new(2.0, 1.0, -12.0);
    frame.camera_3d.far = 200.0;
    frame.sun.direction = Vec3::new(1.0, -1.0, 0.0);
    frame.sun.color = Color::WHITE;
    frame.sun.intensity = 3.0;
    frame.sun.shadows = true;
    frame.environment.fog_density = 0.0;
    frame.post.bloom_enabled = false;
    let material = Material3D {
        albedo: Color::rgb(0.5, 0.53, 0.56),
        roughness: 0.8,
        metallic: 0.0,
        ..Default::default()
    };
    frame.meshes.push(MeshInstanceDesc {
        entity: None,
        layer_bit: 1,
        mesh: phi_scene::MeshSource3D::Shape(MeshShape3D::Plane),
        transform: Mat4::from_translation(Vec3::new(0.0, 0.0, -90.0))
            * Mat4::from_scale(Vec3::new(50.0, 1.0, 200.0)),
        material,
        not_shadow_caster: false,
        not_shadow_receiver: false,
        skin: None,
    });
    for (z, length) in [
        (-2.5, 3.0),
        (-9.0, 3.0),
        (-18.0, 3.0),
        (-34.0, 4.0),
        (-58.0, 6.0),
        (-89.0, 9.0),
        (-121.0, 18.0),
        (-138.0, 10.0),
        (-160.0, 12.0),
    ] {
        frame.meshes.push(MeshInstanceDesc {
            entity: None,
            layer_bit: 1,
            mesh: phi_scene::MeshSource3D::Shape(MeshShape3D::Cube),
            transform: Mat4::from_translation(Vec3::new(0.0, 3.0, z))
                * Mat4::from_scale(Vec3::new(3.0, 6.0, length)),
            material,
            not_shadow_caster: false,
            not_shadow_receiver: false,
            skin: None,
        });
    }
    frame
}
