use std::collections::HashMap;

use glam::Vec3;
use phi_render::{
    generate_primitive, skin_vertices, FrameDesc, LightList, MeshData, SkinningError,
    SkinningWarnings,
};
use phi_scene::{MeshShape3D, MeshSource3D};

use crate::{
    clip::ClipVertex, hdr_image::HdrImage, lighting::Lighting, rasterizer::draw_triangle,
    CpuRenderError,
};

#[derive(Default)]
pub(crate) struct Scene3d {
    depth: Vec<f32>,
    /// The width of the scene of the last draw, for `depth_at`.
    width: u32,
    primitives: HashMap<MeshShape3D, MeshData>,
    skin_warnings: SkinningWarnings,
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
        self.width = scene.width;

        let camera = frame.camera_3d;
        let aspect = scene.width as f32 / scene.height as f32;
        let view_projection = camera.view_projection(aspect);
        let light_lists = LightList::for_frame(frame);

        for (mesh, lights) in frame.meshes.iter().zip(&light_lists) {
            if !camera.layer_mask.includes(mesh.layer_bit) || mesh.material.is_masked_out() {
                continue;
            }
            let mirrored = mesh.mirrored();
            let normal_transform = mesh.transform.inverse().transpose();
            let world_clip = |position: Vec3, normal: Vec3| ClipVertex {
                clip: view_projection * position.extend(1.0),
                position,
                normal,
            };
            let clip = |position: [f32; 3], normal: [f32; 3]| {
                let position = mesh.transform.transform_point3(Vec3::from(position));
                let normal = normal_transform
                    .transform_vector3(Vec3::from(normal))
                    .normalize_or_zero();
                world_clip(position, normal)
            };
            let lighting = Lighting::new(frame, lights, &mesh.material);
            match mesh.mesh {
                MeshSource3D::Shape(shape) => {
                    if mesh.skin.is_some() {
                        self.skin_warnings
                            .warn_once(mesh.mesh, SkinningError::InvalidAttributes);
                        continue;
                    }
                    let primitive = self
                        .primitives
                        .entry(shape)
                        .or_insert_with(|| generate_primitive(shape));
                    let vertices = primitive
                        .vertices
                        .iter()
                        .map(|v| clip(v.position, v.normal))
                        .collect::<Vec<_>>();
                    for triangle in primitive.indices.as_chunks::<3>().0 {
                        draw_mesh_triangle(
                            scene,
                            &mut self.depth,
                            &vertices,
                            triangle.map(u32::from),
                            &lighting,
                            mirrored,
                        );
                    }
                }
                MeshSource3D::Asset(handle) => {
                    let Some(asset) = frame.assets.meshes.get(handle) else {
                        continue;
                    };
                    let vertices = if let Some(skin) = mesh.skin {
                        let posed = match skin
                            .matrices(&frame.joint_matrices)
                            .and_then(|joints| skin_vertices(asset, joints))
                        {
                            Ok(posed) => posed,
                            Err(error) => {
                                self.skin_warnings.warn_once(mesh.mesh, error);
                                continue;
                            }
                        };
                        posed
                            .positions
                            .into_iter()
                            .zip(posed.normals)
                            .map(|(position, normal)| world_clip(position, normal))
                            .collect::<Vec<_>>()
                    } else {
                        asset
                            .positions
                            .iter()
                            .zip(&asset.normals)
                            .map(|(&position, &normal)| clip(position, normal))
                            .collect::<Vec<_>>()
                    };
                    for &triangle in asset.indices.as_chunks::<3>().0 {
                        draw_mesh_triangle(
                            scene,
                            &mut self.depth,
                            &vertices,
                            triangle,
                            &lighting,
                            mirrored,
                        );
                    }
                }
            }
        }
        Ok(())
    }
}

impl Scene3d {
    /// The depth of the nearest opaque surface at a scene pixel, from 0 to 1, or infinity
    /// where no mesh draws.
    pub fn depth_at(&self, x: u32, y: u32) -> f32 {
        self.depth
            .get(y as usize * self.width as usize + x as usize)
            .copied()
            .unwrap_or(f32::INFINITY)
    }
}

fn draw_mesh_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    vertices: &[ClipVertex],
    triangle: [u32; 3],
    lighting: &Lighting<'_>,
    mirrored: bool,
) {
    let [a, b, c] = triangle.map(|index| vertices[index as usize]);
    draw_triangle(scene, depth, [a, b, c], lighting, mirrored);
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
