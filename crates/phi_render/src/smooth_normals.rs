use glam::DVec3;
use std::collections::HashMap;

fn position_key(position: [f32; 3]) -> [u32; 3] {
    position.map(|value| if value == 0.0 { 0 } else { value.to_bits() })
}

fn point(position: [f32; 3]) -> DVec3 {
    DVec3::from_array(position.map(f64::from))
}

// bevy_mod_outline 0.13.0, generate_outline_normals (MIT or Apache-2.0).
// Use f64 so edge and cross products of finite f32 positions cannot overflow.
pub(crate) fn encode_smooth_normals<I: Copy + Into<u32>>(
    vertex_count: usize,
    indices: &[I],
    position: impl Fn(usize) -> [f32; 3],
    normal: impl Fn(usize) -> [f32; 3],
) -> Vec<[f32; 2]> {
    let mut sums = HashMap::<[u32; 3], DVec3>::with_capacity(vertex_count);
    for triangle in indices.chunks_exact(3) {
        let corners =
            [triangle[0], triangle[1], triangle[2]].map(|index| position(index.into() as usize));
        let points = corners.map(point);
        let Some(face) = (points[1] - points[0])
            .cross(points[2] - points[0])
            .try_normalize()
        else {
            continue;
        };
        for corner in 0..3 {
            let a = points[(corner + 1) % 3] - points[corner];
            let b = points[(corner + 2) % 3] - points[corner];
            let angle = a.angle_between(b);
            *sums.entry(position_key(corners[corner])).or_default() += face * angle;
        }
    }
    for sum in sums.values_mut() {
        *sum = sum.normalize_or_zero();
    }
    (0..vertex_count)
        .map(|index| {
            let smooth = sums.entry(position_key(position(index))).or_default();
            if *smooth == DVec3::ZERO {
                // An isolated or degenerate group has no face direction. Use one
                // normal for the whole group so duplicate positions cannot split.
                *smooth = point(normal(index)).try_normalize().unwrap_or(DVec3::Y);
            }
            oct_encode(*smooth)
        })
        .collect()
}

// Octahedral encoding from Cigolle et al., JCGT 2014.
fn oct_encode(normal: DVec3) -> [f32; 2] {
    let n = normal / (normal.x.abs() + normal.y.abs() + normal.z.abs());
    if n.z >= 0.0 {
        [n.x as f32, n.y as f32]
    } else {
        let sign_x = if n.x < 0.0 { -1.0 } else { 1.0 };
        let sign_y = if n.y < 0.0 { -1.0 } else { 1.0 };
        [
            ((1.0 - n.y.abs()) * sign_x) as f32,
            ((1.0 - n.x.abs()) * sign_y) as f32,
        ]
    }
}
