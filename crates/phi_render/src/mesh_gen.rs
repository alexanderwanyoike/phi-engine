use std::f32::consts::TAU;

use bytemuck::{Pod, Zeroable};
use phi_core::Vec3;
use phi_scene::{Mesh, MeshShape3D};

const PYRAMID_TOP: f32 = 0.65;

/// A vertex of a primitive in mesh space.
#[repr(C)]
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
pub struct Vertex3D {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv0: [f32; 2],
    pub tangent: [f32; 4],
}

impl Vertex3D {
    /// Builds the shared vertex layout from the attributes of a loaded mesh.
    pub fn from_mesh(mesh: &Mesh) -> Vec<Self> {
        mesh.positions
            .iter()
            .zip(&mesh.normals)
            .enumerate()
            .map(|(index, (&position, &normal))| {
                let tangent = mesh.tangents.as_ref().map_or_else(
                    || {
                        Vec3::from_array(normal)
                            .try_normalize()
                            .map_or(Vec3::X, |normal| normal.any_orthonormal_vector())
                            .extend(1.0)
                            .to_array()
                    },
                    |values| values[index],
                );
                Self {
                    position,
                    normal,
                    uv0: mesh.uv0.as_ref().map_or([0.0; 2], |values| values[index]),
                    tangent,
                }
            })
            .collect()
    }
}

/// An indexed mesh of triangles.
#[derive(Debug)]
pub struct MeshData {
    pub vertices: Vec<Vertex3D>,
    pub indices: Vec<u16>,
}

/// The smallest box that holds the primitive, as its lowest and its highest corner.
pub fn primitive_bounds(shape: MeshShape3D) -> (Vec3, Vec3) {
    match shape {
        MeshShape3D::Cube | MeshShape3D::Sphere | MeshShape3D::Cylinder => {
            (Vec3::splat(-0.5), Vec3::splat(0.5))
        }
        MeshShape3D::Plane => (Vec3::new(-0.5, 0.0, -0.5), Vec3::new(0.5, 0.0, 0.5)),
        MeshShape3D::Pyramid => (Vec3::splat(-0.5), Vec3::new(0.5, PYRAMID_TOP, 0.5)),
    }
}

/// Generates the indexed triangle mesh for a built-in shape.
pub fn generate_primitive(shape: MeshShape3D) -> MeshData {
    match shape {
        MeshShape3D::Cube => gen_cube(),
        MeshShape3D::Sphere => gen_sphere(24, 16),
        MeshShape3D::Plane => gen_plane(),
        MeshShape3D::Cylinder => gen_cylinder(24),
        MeshShape3D::Pyramid => gen_pyramid(),
    }
}

fn gen_cube() -> MeshData {
    let faces: [([f32; 3], [[f32; 3]; 4]); 6] = [
        (
            [0.0, 0.0, 1.0],
            [
                [-0.5, -0.5, 0.5],
                [0.5, -0.5, 0.5],
                [0.5, 0.5, 0.5],
                [-0.5, 0.5, 0.5],
            ],
        ),
        (
            [0.0, 0.0, -1.0],
            [
                [0.5, -0.5, -0.5],
                [-0.5, -0.5, -0.5],
                [-0.5, 0.5, -0.5],
                [0.5, 0.5, -0.5],
            ],
        ),
        (
            [1.0, 0.0, 0.0],
            [
                [0.5, -0.5, 0.5],
                [0.5, -0.5, -0.5],
                [0.5, 0.5, -0.5],
                [0.5, 0.5, 0.5],
            ],
        ),
        (
            [-1.0, 0.0, 0.0],
            [
                [-0.5, -0.5, -0.5],
                [-0.5, -0.5, 0.5],
                [-0.5, 0.5, 0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
        (
            [0.0, 1.0, 0.0],
            [
                [-0.5, 0.5, 0.5],
                [0.5, 0.5, 0.5],
                [0.5, 0.5, -0.5],
                [-0.5, 0.5, -0.5],
            ],
        ),
        (
            [0.0, -1.0, 0.0],
            [
                [-0.5, -0.5, -0.5],
                [0.5, -0.5, -0.5],
                [0.5, -0.5, 0.5],
                [-0.5, -0.5, 0.5],
            ],
        ),
    ];

    let mut vertices = Vec::with_capacity(24);
    let mut indices = Vec::with_capacity(36);
    for (normal, corners) in faces {
        let base = vertices.len() as u16;
        let tangent = (Vec3::from_array(corners[1]) - Vec3::from_array(corners[0]))
            .normalize()
            .extend(-1.0)
            .to_array();
        // The UV origin is at the top left, as in the glTF texture coordinates.
        // The cuboid and sphere UV layout follows Bevy 0.20 (MIT or Apache-2.0).
        for (pos, uv0) in corners
            .into_iter()
            .zip([[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]])
        {
            vertices.push(Vertex3D {
                position: pos,
                normal,
                uv0,
                tangent,
            });
        }
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    MeshData { vertices, indices }
}

fn gen_plane() -> MeshData {
    let vertices = vec![
        Vertex3D {
            position: [-0.5, 0.0, 0.5],
            normal: [0.0, 1.0, 0.0],
            uv0: [0.0, 1.0],
            tangent: [1.0, 0.0, 0.0, -1.0],
        },
        Vertex3D {
            position: [0.5, 0.0, 0.5],
            normal: [0.0, 1.0, 0.0],
            uv0: [1.0, 1.0],
            tangent: [1.0, 0.0, 0.0, -1.0],
        },
        Vertex3D {
            position: [0.5, 0.0, -0.5],
            normal: [0.0, 1.0, 0.0],
            uv0: [1.0, 0.0],
            tangent: [1.0, 0.0, 0.0, -1.0],
        },
        Vertex3D {
            position: [-0.5, 0.0, -0.5],
            normal: [0.0, 1.0, 0.0],
            uv0: [0.0, 0.0],
            tangent: [1.0, 0.0, 0.0, -1.0],
        },
    ];
    let indices = vec![0, 1, 2, 0, 2, 3];
    MeshData { vertices, indices }
}

fn gen_sphere(sectors: u16, stacks: u16) -> MeshData {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    for i in 0..=stacks {
        let v = i as f32 / stacks as f32;
        let phi = v * std::f32::consts::PI;
        for j in 0..=sectors {
            let u = j as f32 / sectors as f32;
            let theta = u * TAU;
            let x = phi.sin() * theta.cos();
            let y = phi.cos();
            let z = phi.sin() * theta.sin();
            vertices.push(Vertex3D {
                position: [x * 0.5, y * 0.5, z * 0.5],
                normal: [x, y, z],
                uv0: [u, v],
                tangent: [-theta.sin(), 0.0, theta.cos(), 1.0],
            });
        }
    }
    let stride = sectors + 1;
    for i in 0..stacks {
        for j in 0..sectors {
            let a = i * stride + j;
            let b = a + stride;
            indices.extend_from_slice(&[a, a + 1, b, a + 1, b + 1, b]);
        }
    }
    MeshData { vertices, indices }
}

fn gen_cylinder(segments: u16) -> MeshData {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // Side wall
    for i in 0..=segments {
        let a = (i as f32 / segments as f32) * TAU;
        let (c, s) = (a.cos(), a.sin());
        vertices.push(Vertex3D {
            position: [c * 0.5, -0.5, s * 0.5],
            normal: [c, 0.0, s],
            uv0: [i as f32 / segments as f32, 1.0],
            tangent: [-s, 0.0, c, 1.0],
        });
        vertices.push(Vertex3D {
            position: [c * 0.5, 0.5, s * 0.5],
            normal: [c, 0.0, s],
            uv0: [i as f32 / segments as f32, 0.0],
            tangent: [-s, 0.0, c, 1.0],
        });
    }
    for i in 0..segments {
        let base = i * 2;
        indices.extend_from_slice(&[base, base + 1, base + 2, base + 2, base + 1, base + 3]);
    }

    // Top & bottom caps
    for (y, ny, flip) in [(0.5f32, 1.0f32, false), (-0.5f32, -1.0f32, true)] {
        let center = vertices.len() as u16;
        vertices.push(Vertex3D {
            position: [0.0, y, 0.0],
            normal: [0.0, ny, 0.0],
            uv0: [0.5, 0.5],
            tangent: [1.0, 0.0, 0.0, -ny],
        });
        let ring_start = vertices.len() as u16;
        for i in 0..=segments {
            let a = (i as f32 / segments as f32) * TAU;
            vertices.push(Vertex3D {
                position: [a.cos() * 0.5, y, a.sin() * 0.5],
                normal: [0.0, ny, 0.0],
                uv0: [a.cos() * 0.5 + 0.5, a.sin() * 0.5 + 0.5],
                tangent: [1.0, 0.0, 0.0, -ny],
            });
        }
        for i in 0..segments {
            if flip {
                indices.extend_from_slice(&[center, ring_start + i, ring_start + i + 1]);
            } else {
                indices.extend_from_slice(&[center, ring_start + i + 1, ring_start + i]);
            }
        }
    }

    MeshData { vertices, indices }
}

fn gen_pyramid() -> MeshData {
    let apex = Vec3::new(0.0, PYRAMID_TOP, 0.0);
    let b0 = Vec3::new(-0.5, -0.5, 0.5);
    let b1 = Vec3::new(0.5, -0.5, 0.5);
    let b2 = Vec3::new(0.5, -0.5, -0.5);
    let b3 = Vec3::new(-0.5, -0.5, -0.5);

    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    let push_tri = |verts: &mut Vec<Vertex3D>, idxs: &mut Vec<u16>, a: Vec3, b: Vec3, c: Vec3| {
        let n = (b - a).cross(c - a).normalize();
        let base = verts.len() as u16;
        let corners = [a, b, c];
        let (uvs, tangent) = if n.y < -0.99 {
            (
                corners.map(|p| [p.x + 0.5, p.z + 0.5]),
                [1.0, 0.0, 0.0, 1.0],
            )
        } else {
            (
                [[0.0, 1.0], [1.0, 1.0], [0.5, 0.0]],
                (b - a).normalize().extend(-1.0).to_array(),
            )
        };
        for (p, uv0) in corners.into_iter().zip(uvs) {
            verts.push(Vertex3D {
                position: p.to_array(),
                normal: n.to_array(),
                uv0,
                tangent,
            });
        }
        idxs.extend_from_slice(&[base, base + 1, base + 2]);
    };

    push_tri(&mut vertices, &mut indices, b0, b1, apex);
    push_tri(&mut vertices, &mut indices, b1, b2, apex);
    push_tri(&mut vertices, &mut indices, b2, b3, apex);
    push_tri(&mut vertices, &mut indices, b3, b0, apex);
    push_tri(&mut vertices, &mut indices, b0, b3, b2);
    push_tri(&mut vertices, &mut indices, b0, b2, b1);

    MeshData { vertices, indices }
}

#[cfg(test)]
mod tests {
    use phi_core::Vec3;
    use phi_scene::MeshShape3D;

    use super::{generate_primitive, primitive_bounds};

    #[test]
    fn each_primitive_fits_in_its_bounds_and_touches_each_side() {
        for shape in [
            MeshShape3D::Cube,
            MeshShape3D::Sphere,
            MeshShape3D::Plane,
            MeshShape3D::Cylinder,
            MeshShape3D::Pyramid,
        ] {
            let positions: Vec<Vec3> = generate_primitive(shape)
                .vertices
                .iter()
                .map(|vertex| Vec3::from(vertex.position))
                .collect();
            let lowest = positions.iter().copied().fold(Vec3::MAX, Vec3::min);
            let highest = positions.iter().copied().fold(Vec3::MIN, Vec3::max);
            let (min, max) = primitive_bounds(shape);
            assert!(
                lowest.abs_diff_eq(min, 1e-6) && highest.abs_diff_eq(max, 1e-6),
                "{shape:?} spans {lowest} to {highest}, not {min} to {max}"
            );
        }
    }
}
