use std::collections::HashMap;

use glam::{Mat4, Vec3};
use phi_render::{generate_primitive, FrameDesc, LightList, MeshData};
use phi_scene::MeshShape3D;

use crate::{
    clip::ClipVertex, hdr_image::HdrImage, lighting::Lighting, rasterizer::draw_triangle,
    CpuRenderError,
};

#[derive(Default)]
pub(crate) struct Scene3d {
    depth: Vec<f32>,
    primitives: HashMap<MeshShape3D, MeshData>,
}

impl Scene3d {
    pub fn draw(&mut self, scene: &mut HdrImage, frame: &FrameDesc) -> Result<(), CpuRenderError> {
        sky(scene, frame);
        if self.depth.len() != scene.pixels.len() {
            self.depth.clear();
            self.depth
                .try_reserve_exact(scene.pixels.len())
                .map_err(|_| CpuRenderError::TargetSize {
                    width: scene.width,
                    height: scene.height,
                })?;
            self.depth.resize(scene.pixels.len(), f32::INFINITY);
        }
        self.depth.fill(f32::INFINITY);

        let camera = frame.camera_3d;
        let aspect = scene.width as f32 / scene.height as f32;
        let projection = Mat4::perspective_rh(
            camera.fov_y_degrees.to_radians(),
            aspect.max(0.1),
            camera.near,
            camera.far,
        );
        let view = Mat4::look_at_rh(camera.position, camera.target, camera.up);
        let view_projection = projection * view;
        let light_lists = LightList::for_each_mesh(&frame.meshes, &frame.point_lights);

        for (mesh, lights) in frame.meshes.iter().zip(&light_lists) {
            let primitive = self
                .primitives
                .entry(mesh.shape)
                .or_insert_with(|| generate_primitive(mesh.shape));
            let normal_transform = mesh.transform.inverse().transpose();
            let vertices: Vec<_> = primitive
                .vertices
                .iter()
                .map(|vertex| {
                    let position = mesh.transform.transform_point3(Vec3::from(vertex.position));
                    let normal = normal_transform
                        .transform_vector3(Vec3::from(vertex.normal))
                        .normalize_or_zero();
                    ClipVertex {
                        clip: view_projection * position.extend(1.0),
                        position,
                        normal,
                    }
                })
                .collect();
            let lighting = Lighting::new(frame, lights, &mesh.material);
            for triangle in primitive.indices.as_chunks::<3>().0 {
                let indices = [
                    usize::from(triangle[0]),
                    usize::from(triangle[1]),
                    usize::from(triangle[2]),
                ];
                draw_triangle(
                    scene,
                    &mut self.depth,
                    [
                        vertices[indices[0]],
                        vertices[indices[1]],
                        vertices[indices[2]],
                    ],
                    &lighting,
                );
            }
        }
        Ok(())
    }
}

fn sky(scene: &mut HdrImage, frame: &FrameDesc) {
    let environment = &frame.environment;
    let zenith = Vec3::from(environment.sky_zenith.to_rgb_array());
    let horizon = Vec3::from(environment.sky_horizon.to_rgb_array());
    let glow = Vec3::from(environment.sky_horizon_glow.to_rgb_array());
    for y in 0..scene.height {
        let v = (y as f32 + 0.5) / scene.height as f32;
        let curve = (1.0 - v).clamp(0.0, 1.0).powf(0.65);
        let band = (-(v - 0.52).abs() * 7.5).exp();
        let color = horizon.lerp(zenith, curve) + glow * band;
        let start = y as usize * scene.width as usize;
        scene.pixels[start..start + scene.width as usize].fill(color);
    }
}
