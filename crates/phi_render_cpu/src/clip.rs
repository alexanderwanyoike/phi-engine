use std::ops::{Add, Mul};

use glam::Vec4;

/// The values of a vertex that blend over a polygon.
pub(crate) trait Attributes: Copy + Add<Output = Self> + Mul<f32, Output = Self> {}

impl<T: Copy + Add<Output = T> + Mul<f32, Output = T>> Attributes for T {}

/// A vertex in homogeneous clip space with attributes for perspective-correct interpolation.
#[derive(Clone, Copy)]
pub(crate) struct ClipVertex<A> {
    pub clip: Vec4,
    pub attributes: A,
}

impl<A: Attributes> ClipVertex<A> {
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            clip: self.clip.lerp(other.clip, t),
            attributes: self.attributes * (1.0 - t) + other.attributes * t,
        }
    }

    fn distances(self) -> [f32; 6] {
        plane_distances(self.clip)
    }

    pub fn inside(self) -> bool {
        self.distances().into_iter().all(|d| d >= 0.0)
    }
}

const NEAR: usize = 4;
const FAR: usize = 5;

/// The distances of a clip-space point inside the six frustum planes. WGSL and the engine's
/// projection use zero-to-one depth.
fn plane_distances(v: Vec4) -> [f32; 6] {
    [v.w + v.x, v.w - v.x, v.w + v.y, v.w - v.y, v.z, v.w - v.z]
}

/// Cuts the line at the near and the far plane, as the GPU does. The pixel bounds of the
/// picture cut the rest.
pub(crate) fn clip_line(mut start: Vec4, mut end: Vec4) -> Option<[Vec4; 2]> {
    for plane in [NEAR, FAR] {
        let from_start = plane_distances(start)[plane];
        let from_end = plane_distances(end)[plane];
        if from_start < 0.0 && from_end < 0.0 {
            return None;
        }
        if from_start < 0.0 {
            start = start.lerp(end, from_start / (from_start - from_end));
        } else if from_end < 0.0 {
            end = end.lerp(start, from_end / (from_end - from_start));
        }
    }
    Some([start, end])
}

/// Clips the convex polygon to the six homogeneous frustum planes, keeping attributes on new
/// edges.
pub(crate) fn clip_polygon<A: Attributes>(mut polygon: Vec<ClipVertex<A>>) -> Vec<ClipVertex<A>> {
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
                    NEAR => clip.z = 0.0,
                    FAR => clip.z = clip.w,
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
