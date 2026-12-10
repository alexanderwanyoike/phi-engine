use glam::{Vec3, Vec4};

const MAX_CLIP_VERTICES: usize = 12;

/// A vertex in homogeneous clip space with attributes for perspective-correct interpolation.
#[derive(Clone, Copy)]
pub(crate) struct ClipVertex {
    pub clip: Vec4,
    pub position: Vec3,
    pub normal: Vec3,
}

impl ClipVertex {
    #[inline]
    fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            clip: self.clip.lerp(other.clip, t),
            position: self.position.lerp(other.position, t),
            normal: self.normal.lerp(other.normal, t),
        }
    }

    #[inline]
    fn plane_distance(self, plane: usize) -> f32 {
        let v = self.clip;
        match plane {
            0 => v.w + v.x,
            1 => v.w - v.x,
            2 => v.w + v.y,
            3 => v.w - v.y,
            4 => v.z,
            5 => v.w - v.z,
            _ => unreachable!("invalid clip plane {plane}"),
        }
    }

    /// Six-bit frustum outcode (one bit per clip plane that this vertex lies outside).
    #[inline]
    pub fn outcode(self) -> u8 {
        let v = self.clip;
        u8::from(v.w + v.x < 0.0)
            | (u8::from(v.w - v.x < 0.0) << 1)
            | (u8::from(v.w + v.y < 0.0) << 2)
            | (u8::from(v.w - v.y < 0.0) << 3)
            | (u8::from(v.z < 0.0) << 4)
            | (u8::from(v.w - v.z < 0.0) << 5)
    }
}

pub(crate) struct ClipPolygon {
    vertices: [ClipVertex; MAX_CLIP_VERTICES],
    len: usize,
}

impl ClipPolygon {
    #[inline]
    pub fn as_slice(&self) -> &[ClipVertex] {
        &self.vertices[..self.len]
    }
}

/// Clips the triangle to the active homogeneous frustum planes on the stack without allocating,
/// keeping attributes on new edges. WGSL and the engine's projection use zero-to-one depth.
pub(crate) fn clip_triangle(triangle: [ClipVertex; 3], plane_mask: u8) -> ClipPolygon {
    let mut current_buf = [triangle[0]; MAX_CLIP_VERTICES];
    current_buf[0] = triangle[0];
    current_buf[1] = triangle[1];
    current_buf[2] = triangle[2];
    let mut current_len = 3usize;
    let mut next_buf = [triangle[0]; MAX_CLIP_VERTICES];

    for plane in 0..6 {
        if plane_mask & (1 << plane) == 0 {
            continue;
        }
        if current_len < 3 {
            current_len = 0;
            break;
        }
        let mut previous = current_buf[current_len - 1];
        let mut previous_distance = previous.plane_distance(plane);
        let mut next_len = 0usize;

        for &current in &current_buf[..current_len] {
            let current_distance = current.plane_distance(plane);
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
                next_buf[next_len] = intersection;
                next_len += 1;
            }
            if current_distance >= 0.0 {
                next_buf[next_len] = current;
                next_len += 1;
            }
            previous = current;
            previous_distance = current_distance;
        }
        current_buf[..next_len].copy_from_slice(&next_buf[..next_len]);
        current_len = next_len;
    }

    ClipPolygon {
        vertices: current_buf,
        len: current_len,
    }
}
