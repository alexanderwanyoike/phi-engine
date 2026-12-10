use std::collections::HashMap;

use glam::{Mat3, Mat4, Vec2, Vec3, Vec4};
use phi_render::{generate_primitive, FrameDesc, MeshData, MeshInstanceDesc, RenderAssets};
use phi_scene::{MeshShape3D, MeshSource3D};

use crate::{
    clip::ClipVertex,
    hdr_image::HdrImage,
    lighting::{FrameLighting, Lighting, PreparedLocalLights},
    rasterizer::{draw_prepared_triangle, PreparedVertex},
    CpuRenderError,
};

#[derive(Clone, Copy)]
struct FrustumPlane {
    normal: Vec3,
    abs_normal: Vec3,
    d: f32,
}

impl FrustumPlane {
    fn from_vec4(v: Vec4) -> Self {
        let normal = v.truncate();
        Self {
            normal,
            abs_normal: normal.abs(),
            d: v.w,
        }
    }
}

struct CameraFrustum {
    planes: [FrustumPlane; 6],
}

impl CameraFrustum {
    fn from_view_proj(view_proj: Mat4) -> Self {
        let r0 = view_proj.row(0);
        let r1 = view_proj.row(1);
        let r2 = view_proj.row(2);
        let r3 = view_proj.row(3);
        Self {
            planes: [
                FrustumPlane::from_vec4(r3 + r0),
                FrustumPlane::from_vec4(r3 - r0),
                FrustumPlane::from_vec4(r3 + r1),
                FrustumPlane::from_vec4(r3 - r1),
                FrustumPlane::from_vec4(r2),
                FrustumPlane::from_vec4(r3 - r2),
            ],
        }
    }

    #[inline]
    fn intersects_box(&self, centre: Vec3, half: Vec3) -> bool {
        if !centre.is_finite() || !half.is_finite() {
            return true;
        }
        for plane in &self.planes {
            if plane.normal.dot(centre) + plane.abs_normal.dot(half) + plane.d < 0.0 {
                return false;
            }
        }
        true
    }
}

fn world_box(mesh: &MeshInstanceDesc, assets: &RenderAssets) -> Option<(Vec3, Vec3)> {
    let (min, max) = mesh.bounds(assets)?;
    let centre = mesh.transform.transform_point3((min + max) * 0.5);
    let half = Mat3::from_mat4(mesh.transform).abs() * ((max - min) * 0.5);
    Some((centre - half, centre + half))
}

#[derive(Clone, Copy)]
struct VisibleMesh {
    sort_depth: f32,
    index: usize,
    bounds: Option<(Vec3, Vec3)>,
}

#[derive(Default)]
pub(crate) struct Scene3d {
    depth: Vec<f32>,
    primitives: HashMap<MeshShape3D, MeshData>,
    vertices: Vec<PreparedVertex>,
    visible_meshes: Vec<VisibleMesh>,
    local_lights: PreparedLocalLights,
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
        let frustum = CameraFrustum::from_view_proj(view_projection);
        let frame_lighting = FrameLighting::new(frame);
        self.local_lights.prepare(frame);

        let cam_forward = (camera.target - camera.position).normalize_or_zero();
        let cam_forward_abs = cam_forward.abs();
        self.visible_meshes.clear();
        for (index, mesh) in frame.meshes.iter().enumerate() {
            if mesh.material.is_masked_out() {
                continue;
            }
            let bounds = world_box(mesh, &frame.assets);
            let sort_depth = if let Some((min, max)) = bounds {
                let centre = (min + max) * 0.5;
                let half = (max - min) * 0.5;
                if !frustum.intersects_box(centre, half) {
                    continue;
                }
                // Farthest AABB corner along camera forward puts close props before large floors.
                (centre - camera.position).dot(cam_forward) + half.dot(cam_forward_abs)
            } else {
                f32::INFINITY
            };
            self.visible_meshes.push(VisibleMesh {
                sort_depth,
                index,
                bounds,
            });
        }
        self.visible_meshes
            .sort_by(|a, b| a.sort_depth.total_cmp(&b.sort_depth));

        let screen_size = Vec2::new(scene.width as f32, scene.height as f32);
        for &visible in &self.visible_meshes {
            let mesh = &frame.meshes[visible.index];
            let bounds = visible.bounds;
            let mirrored = mesh.transform.determinant() < 0.0;
            let normal_transform = Mat3::from_mat4(mesh.transform).inverse().transpose();
            let model = mesh.transform;
            let lighting =
                Lighting::for_box(frame_lighting, &self.local_lights, bounds, &mesh.material);

            self.vertices.clear();
            match mesh.mesh {
                MeshSource3D::Shape(shape) => {
                    let primitive = self
                        .primitives
                        .entry(shape)
                        .or_insert_with(|| generate_primitive(shape));
                    self.vertices.extend(primitive.vertices.iter().map(|v| {
                        let position = model.transform_point3(Vec3::from(v.position));
                        let normal = (normal_transform * Vec3::from(v.normal)).normalize_or_zero();
                        PreparedVertex::new(
                            ClipVertex {
                                clip: view_projection * position.extend(1.0),
                                position,
                                normal,
                            },
                            screen_size,
                        )
                    }));
                    for triangle in primitive.indices.as_chunks::<3>().0 {
                        draw_mesh_triangle(
                            scene,
                            &mut self.depth,
                            &self.vertices,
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
                    self.vertices
                        .extend(asset.positions.iter().zip(&asset.normals).map(
                            |(&position, &normal)| {
                                let position = model.transform_point3(Vec3::from(position));
                                let normal =
                                    (normal_transform * Vec3::from(normal)).normalize_or_zero();
                                PreparedVertex::new(
                                    ClipVertex {
                                        clip: view_projection * position.extend(1.0),
                                        position,
                                        normal,
                                    },
                                    screen_size,
                                )
                            },
                        ));
                    for &triangle in asset.indices.as_chunks::<3>().0 {
                        draw_mesh_triangle(
                            scene,
                            &mut self.depth,
                            &self.vertices,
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

#[inline]
fn draw_mesh_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    vertices: &[PreparedVertex],
    triangle: [u32; 3],
    lighting: &Lighting,
    mirrored: bool,
) {
    let [a, b, c] = triangle.map(|index| vertices[index as usize]);
    draw_prepared_triangle(scene, depth, [a, b, c], lighting, mirrored);
}

fn sky(scene: &mut HdrImage, frame: &FrameDesc) {
    let environment = &frame.environment;
    let zenith = Vec3::from(environment.sky_zenith.to_rgb_array());
    let horizon = Vec3::from(environment.sky_horizon.to_rgb_array());
    let glow = Vec3::from(environment.sky_horizon_glow.to_rgb_array());
    let inv_height = (scene.height as f32).recip();
    let width = scene.width as usize;
    for y in 0..scene.height {
        let v = (y as f32 + 0.5) * inv_height;
        let curve = (1.0 - v).clamp(0.0, 1.0).powf(0.65);
        let band = (-(v - 0.52).abs() * 7.5).exp();
        let color = horizon.lerp(zenith, curve) + glow * band;
        let start = y as usize * width;
        scene.pixels[start..start + width].fill(color);
    }
}
