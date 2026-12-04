use glam::{Vec3, Vec4};

/// A vertex in homogeneous clip space with attributes for perspective-correct interpolation.
#[derive(Clone, Copy)]
pub(crate) struct ClipVertex {
    pub clip: Vec4,
    pub position: Vec3,
    pub normal: Vec3,
}

impl ClipVertex {
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            clip: self.clip.lerp(other.clip, t),
            position: self.position.lerp(other.position, t),
            normal: self.normal.lerp(other.normal, t),
        }
    }

    fn distances(self) -> [f32; 6] {
        let v = self.clip;
        [v.w + v.x, v.w - v.x, v.w + v.y, v.w - v.y, v.z, v.w - v.z]
    }

    pub fn inside(self) -> bool {
        self.distances().into_iter().all(|d| d >= 0.0)
    }
}

/// Clips the triangle to the six homogeneous frustum planes, keeping attributes on new edges.
/// WGSL and the engine's projection use zero-to-one depth.
pub(crate) fn clip_triangle(triangle: [ClipVertex; 3]) -> Vec<ClipVertex> {
    let mut polygon = triangle.to_vec();
    for plane in 0..6 {
        let Some(&last) = polygon.last() else {
            break;
        };
        let mut previous = last;
        let mut previous_distance = previous.distances()[plane];
        let mut output = Vec::with_capacity(polygon.len() + 1);
        for current in polygon {
            let current_distance = current.distances()[plane];
            if (previous_distance >= 0.0) != (current_distance >= 0.0) {
                // Adjacent triangles traverse the same edge in opposite directions.
                let (inside, outside, inside_distance, outside_distance) =
                    if previous_distance >= 0.0 {
                        (previous, current, previous_distance, current_distance)
                    } else {
                        (current, previous, current_distance, previous_distance)
                    };
                let t = inside_distance / (inside_distance - outside_distance);
                let mut intersection = inside.lerp(outside, t);
                let clip = &mut intersection.clip;
                // Rounding can move the intersection outside its plane.
                match plane {
                    0 => clip.x = -clip.w,
                    1 => clip.x = clip.w,
                    2 => clip.y = -clip.w,
                    3 => clip.y = clip.w,
                    4 => clip.z = 0.0,
                    5 => clip.z = clip.w,
                    _ => unreachable!("invalid clip plane {plane}"),
                }
                output.push(intersection);
            }
            if current_distance >= 0.0 {
                output.push(current);
            }
            previous = current;
            previous_distance = current_distance;
        }
        polygon = output;
    }
    polygon
}
