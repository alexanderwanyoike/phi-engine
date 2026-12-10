use phi_core::{Mat4, Vec3, Vec4};

#[derive(Debug, Clone, Copy)]
struct Plane {
    normal: Vec3,
    abs_normal: Vec3,
    d: f32,
}

impl Plane {
    fn from_vec4(v: Vec4) -> Self {
        let normal = v.truncate();
        Self {
            normal,
            abs_normal: normal.abs(),
            d: v.w,
        }
    }
}

/// Six clip planes extracted from a `clip_from_world` matrix using wgpu's `[0, 1]` NDC depth range.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frustum {
    planes: [Plane; 6],
}

impl Frustum {
    pub(crate) fn from_clip_from_world(clip_from_world: Mat4) -> Self {
        let r0 = clip_from_world.row(0);
        let r1 = clip_from_world.row(1);
        let r2 = clip_from_world.row(2);
        let r3 = clip_from_world.row(3);
        Self {
            planes: [
                Plane::from_vec4(r3 + r0), // left:   x >= -w
                Plane::from_vec4(r3 - r0), // right:  x <=  w
                Plane::from_vec4(r3 + r1), // bottom: y >= -w
                Plane::from_vec4(r3 - r1), // top:    y <=  w
                Plane::from_vec4(r2),      // near:   z >=  0
                Plane::from_vec4(r3 - r2), // far:    z <=  w
            ],
        }
    }

    /// Returns `false` only when the world-space AABB defined by `centre` and non-negative
    /// `half_extents` lies completely outside at least one clip plane. Non-finite bounds are
    /// conservatively kept visible.
    #[inline]
    pub(crate) fn intersects_box(&self, centre: Vec3, half_extents: Vec3) -> bool {
        if !centre.is_finite() || !half_extents.is_finite() {
            return true;
        }
        for plane in &self.planes {
            let max_signed_dist =
                plane.normal.dot(centre) + plane.abs_normal.dot(half_extents) + plane.d;
            if max_signed_dist < 0.0 {
                return false;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::Frustum;
    use phi_core::{Mat4, Vec3};

    #[test]
    fn perspective_frustum_keeps_visible_and_culls_outside_boxes() {
        let view = Mat4::look_at_rh(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
        let proj = Mat4::perspective_rh(60_f32.to_radians(), 16.0 / 9.0, 0.1, 50.0);
        let frustum = Frustum::from_clip_from_world(proj * view);

        assert!(frustum.intersects_box(Vec3::ZERO, Vec3::splat(0.5)));
        assert!(frustum.intersects_box(Vec3::new(0.0, 0.0, -40.0), Vec3::splat(0.5)));
        // Behind the camera
        assert!(!frustum.intersects_box(Vec3::new(0.0, 0.0, 10.0), Vec3::splat(0.5)));
        // Beyond the far plane
        assert!(!frustum.intersects_box(Vec3::new(0.0, 0.0, -50.0), Vec3::splat(0.5)));
        // Far to the right
        assert!(!frustum.intersects_box(Vec3::new(30.0, 0.0, 0.0), Vec3::splat(0.5)));
        // Large box straddling the near plane stays visible
        assert!(frustum.intersects_box(Vec3::new(0.0, 0.0, 5.0), Vec3::splat(2.0)));
    }

    #[test]
    fn orthographic_frustum_matches_depth_and_side_bounds() {
        let view = Mat4::look_to_rh(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
        let proj = Mat4::orthographic_rh(-10.0, 10.0, -10.0, 10.0, 1.0, 20.0);
        let frustum = Frustum::from_clip_from_world(proj * view);

        assert!(frustum.intersects_box(Vec3::new(0.0, 0.0, -10.0), Vec3::splat(0.5)));
        assert!(!frustum.intersects_box(Vec3::new(12.0, 0.0, -10.0), Vec3::splat(0.5)));
        assert!(!frustum.intersects_box(Vec3::new(0.0, 0.0, 0.0), Vec3::splat(0.5)));
        assert!(!frustum.intersects_box(Vec3::new(0.0, 0.0, -22.0), Vec3::splat(0.5)));
    }

    #[test]
    fn non_finite_bounds_are_conservatively_kept_visible() {
        let view = Mat4::look_at_rh(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
        let proj = Mat4::perspective_rh(60_f32.to_radians(), 1.0, 0.1, 50.0);
        let frustum = Frustum::from_clip_from_world(proj * view);

        assert!(frustum.intersects_box(Vec3::splat(f32::NAN), Vec3::ONE));
        assert!(frustum.intersects_box(Vec3::ZERO, Vec3::splat(f32::INFINITY)));
    }
}
