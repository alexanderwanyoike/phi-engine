use glam::Vec3;
use gltf::mesh::{Mode, Semantic};

use crate::Mesh;

pub(super) fn read(
    primitive: &gltf::Primitive<'_>,
    buffers: &[Vec<u8>],
    joint_count: Option<usize>,
) -> Result<(Mesh, usize), String> {
    if primitive.mode() != Mode::Triangles {
        return Err("Only triangle lists are supported".into());
    }
    super::accessors::validate(primitive, buffers)?;
    let reader = primitive.reader(|buffer| buffers.get(buffer.index()).map(Vec::as_slice));
    let positions: Vec<_> = reader
        .read_positions()
        .ok_or("Missing positions")?
        .collect();
    if positions.is_empty() || positions.iter().flatten().any(|value| !value.is_finite()) {
        return Err("Positions must be finite and nonempty".into());
    }
    let count = u32::try_from(positions.len()).map_err(|_| "Too many vertices")?;
    let indices = match reader.read_indices() {
        Some(indices) => indices.into_u32().collect(),
        None if primitive.indices().is_none() => (0..count).collect::<Vec<_>>(),
        None => return Err("Cannot read indices".into()),
    };
    if indices.is_empty() || indices.len() % 3 != 0 || indices.iter().any(|index| *index >= count) {
        return Err("Invalid triangle indices".into());
    }
    let normals = optional(
        primitive,
        Semantic::Normals,
        reader.read_normals(),
        positions.len(),
    )?;
    let uv0 = optional(
        primitive,
        Semantic::TexCoords(0),
        reader.read_tex_coords(0).map(|values| values.into_f32()),
        positions.len(),
    )?;
    let uv1 = optional(
        primitive,
        Semantic::TexCoords(1),
        reader.read_tex_coords(1).map(|values| values.into_f32()),
        positions.len(),
    )?;
    let tangents = optional(
        primitive,
        Semantic::Tangents,
        reader.read_tangents(),
        positions.len(),
    )?;
    let colors = optional(
        primitive,
        Semantic::Colors(0),
        reader.read_colors(0).map(|values| values.into_rgba_f32()),
        positions.len(),
    )?
    .map(|mut values| {
        for color in &mut values {
            *color = color.map(|component| component.clamp(0.0, 1.0));
        }
        values
    });
    let skin = super::skinning::read(primitive, buffers, positions.len())?;
    let mut mesh = Mesh {
        positions,
        normals: normals.unwrap_or_default(),
        uv0,
        uv1,
        tangents,
        colors,
        indices,
        joints: skin.joints,
        weights: skin.weights,
        joint_boxes: Vec::new(),
        bounds: (Vec3::ZERO, Vec3::ZERO),
    };
    if let Some(joint_count) = joint_count {
        super::skinning::validate_skin(&mesh, joint_count)?;
    }
    if mesh.normals.is_empty() {
        flat_normals(&mut mesh)?;
    }
    // Each primitive with UV coordinates gets tangents, so a scene can add a normal map to any
    // model. The glTF import of Godot 4.4 (MIT) does the same with ensure_tangents, in
    // https://github.com/godotengine/godot/blob/4.4-stable/modules/gltf/gltf_document.cpp
    if mesh.tangents.is_none() && mesh.uv0.is_some() {
        super::tangents::generate(&mut mesh)?;
    }
    let (min, max) = mesh.positions.iter().copied().map(Vec3::from_array).fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(min, max), point| (min.min(point), max.max(point)),
    );
    mesh.bounds = (min, max);
    mesh.joint_boxes = super::skinning::joint_boxes(&mesh);
    Ok((mesh, skin.changed_vertices))
}

fn optional<const N: usize>(
    primitive: &gltf::Primitive<'_>,
    semantic: Semantic,
    values: Option<impl Iterator<Item = [f32; N]>>,
    count: usize,
) -> Result<Option<Vec<[f32; N]>>, String> {
    match values {
        Some(values) => {
            let values: Vec<_> = values.collect();
            if values.len() != count || values.iter().flatten().any(|value| !value.is_finite()) {
                return Err(format!("Invalid {semantic:?} attribute"));
            }
            Ok(Some(values))
        }
        None if primitive.get(&semantic).is_none() => Ok(None),
        None => Err(format!("Cannot read {semantic:?} attribute")),
    }
}

// As in Bevy's glTF loader, separate shared vertices before calculating flat normals.
fn flat_normals(mesh: &mut Mesh) -> Result<(), String> {
    let count = u32::try_from(mesh.indices.len()).map_err(|_| "Too many triangle vertices")?;
    mesh.positions = expand(&mesh.positions, &mesh.indices);
    mesh.uv0 = mesh.uv0.take().map(|values| expand(&values, &mesh.indices));
    mesh.uv1 = mesh.uv1.take().map(|values| expand(&values, &mesh.indices));
    mesh.colors = mesh
        .colors
        .take()
        .map(|values| expand(&values, &mesh.indices));
    mesh.joints = mesh
        .joints
        .take()
        .map(|values| expand(&values, &mesh.indices));
    mesh.weights = mesh
        .weights
        .take()
        .map(|values| expand(&values, &mesh.indices));
    // glTF defines new normals independently of any supplied tangent basis.
    mesh.tangents = None;
    mesh.normals = mesh
        .positions
        .chunks_exact(3)
        .flat_map(|triangle| {
            // The edge differences and cross product can exceed the f32 range.
            let a = Vec3::from_array(triangle[0]).as_dvec3();
            let b = Vec3::from_array(triangle[1]).as_dvec3();
            let c = Vec3::from_array(triangle[2]).as_dvec3();
            let normal = (b - a)
                .cross(c - a)
                .normalize_or_zero()
                .as_vec3()
                .to_array();
            [normal; 3]
        })
        .collect();
    mesh.indices = (0..count).collect();
    Ok(())
}

fn expand<T: Copy>(values: &[T], indices: &[u32]) -> Vec<T> {
    indices
        .iter()
        .map(|index| values[*index as usize])
        .collect()
}
