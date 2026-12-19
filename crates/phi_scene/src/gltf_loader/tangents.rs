use std::collections::HashMap;

use bevy_mikktspace::{generate_tangents, Geometry, TangentSpace};
use glam::Vec3;

use crate::Mesh;

struct Primitive<'a> {
    mesh: &'a Mesh,
    uv: &'a [[f32; 2]],
    corners: Vec<Option<[f32; 4]>>,
}

impl Primitive<'_> {
    fn index(&self, face: usize, vert: usize) -> usize {
        self.mesh.indices[face * 3 + vert] as usize
    }
}

// Bevy uses MikkTSpace with indexed triangle geometry. See THIRD_PARTY.md.
impl Geometry for Primitive<'_> {
    fn num_faces(&self) -> usize {
        self.mesh.indices.len() / 3
    }

    fn num_vertices_of_face(&self, _: usize) -> usize {
        3
    }

    fn position(&self, face: usize, vert: usize) -> [f32; 3] {
        self.mesh.positions[self.index(face, vert)]
    }

    fn normal(&self, face: usize, vert: usize) -> [f32; 3] {
        self.mesh.normals[self.index(face, vert)]
    }

    fn tex_coord(&self, face: usize, vert: usize) -> [f32; 2] {
        self.uv[self.index(face, vert)]
    }

    fn set_tangent(&mut self, tangent: Option<TangentSpace>, face: usize, vert: usize) {
        // MikkTSpace gives a bitangent toward larger v. glTF puts the UV origin at the top left
        // and its bitangent toward smaller v, as a Blender glTF export shows, so w changes sign.
        self.corners[face * 3 + vert] = tangent.map(|space| {
            let [x, y, z, w] = space.tangent_encoded();
            [x, y, z, -w]
        });
    }
}

pub(super) fn generate(mesh: &mut Mesh, coord: u32) -> Result<(), String> {
    let uv = match coord {
        0 => mesh.uv0.as_deref(),
        1 => mesh.uv1.as_deref(),
        _ => None,
    }
    .ok_or_else(|| format!("Normal texture needs TEXCOORD_{coord}"))?;
    let mut primitive = Primitive {
        mesh,
        uv,
        corners: vec![None; mesh.indices.len()],
    };
    generate_tangents(&mut primitive).map_err(|error| error.to_string())?;
    let corners = primitive.corners;
    let mut tangents = vec![None; mesh.positions.len()];
    let mut splits = HashMap::new();
    // MikkTSpace supplies one tangent per corner. A vertex shared by different
    // tangent frames must split, for example along a mirrored UV seam.
    for (corner, result) in corners.into_iter().enumerate() {
        let index = mesh.indices[corner];
        let i = index as usize;
        let tangent = result
            .filter(|t| t.iter().all(|value| value.is_finite()))
            .unwrap_or_else(|| fallback(mesh.normals[i]));
        match tangents[i] {
            None => tangents[i] = Some(tangent),
            Some(previous) if previous == tangent => {}
            Some(_) => {
                let key = (index, tangent.map(f32::to_bits));
                let new = match splits.get(&key) {
                    Some(&new) => new,
                    None => {
                        let new = u32::try_from(mesh.positions.len())
                            .map_err(|_| "Too many tangent vertices")?;
                        mesh.positions.push(mesh.positions[i]);
                        mesh.normals.push(mesh.normals[i]);
                        if let Some(uv) = &mut mesh.uv0 {
                            uv.push(uv[i]);
                        }
                        if let Some(uv) = &mut mesh.uv1 {
                            uv.push(uv[i]);
                        }
                        if let Some(colors) = &mut mesh.colors {
                            colors.push(colors[i]);
                        }
                        if let Some(joints) = &mut mesh.joints {
                            joints.push(joints[i]);
                        }
                        if let Some(weights) = &mut mesh.weights {
                            weights.push(weights[i]);
                        }
                        tangents.push(Some(tangent));
                        splits.insert(key, new);
                        new
                    }
                };
                mesh.indices[corner] = new;
            }
        }
    }
    mesh.tangents = Some(
        tangents
            .into_iter()
            .zip(&mesh.normals)
            .map(|(tangent, &normal)| tangent.unwrap_or_else(|| fallback(normal)))
            .collect(),
    );
    Ok(())
}

fn fallback(normal: [f32; 3]) -> [f32; 4] {
    let tangent = Vec3::from_array(normal)
        .try_normalize()
        .map_or(Vec3::X, |normal| normal.any_orthonormal_vector());
    [tangent.x, tangent.y, tangent.z, 1.0]
}
