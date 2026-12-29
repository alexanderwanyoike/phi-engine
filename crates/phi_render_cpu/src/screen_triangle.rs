use glam::{DVec2, Vec2};

use crate::clip::{clip_polygon, Attributes, ClipVertex};

#[derive(Clone, Copy)]
struct ScreenVertex<A> {
    screen: Vec2,
    depth: f32,
    inverse_w: f32,
    attributes_over_w: A,
}

impl<A: Attributes> ScreenVertex<A> {
    fn project(vertex: ClipVertex<A>, size: Vec2) -> Option<Self> {
        if !vertex.clip.is_finite() || vertex.clip.w <= 0.0 {
            return None;
        }
        let inverse_w = vertex.clip.w.recip();
        let ndc = vertex.clip.truncate() * inverse_w;
        let screen = (Vec2::new(ndc.x, -ndc.y) * 0.5 + Vec2::splat(0.5)) * size;
        Some(Self {
            screen,
            depth: ndc.z,
            inverse_w,
            attributes_over_w: vertex.attributes * inverse_w,
        })
    }
}

pub(crate) struct EdgeEquation {
    normal: DVec2,
    constant: f64,
}

impl EdgeEquation {
    pub(crate) fn new(a: Vec2, b: Vec2) -> Self {
        let (a, b) = (a.as_dvec2(), b.as_dvec2());
        // As in Mesa llvmpipe, shared endpoints give opposite coefficients when reversed.
        // Double precision keeps cancellation small for thin triangles far from the origin.
        Self {
            normal: DVec2::new(a.y - b.y, b.x - a.x),
            constant: a.perp_dot(b),
        }
    }

    pub(crate) fn at(&self, point: DVec2) -> f64 {
        self.normal.dot(point) + self.constant
    }

    pub(crate) fn is_top_left(&self, winding: f64) -> bool {
        let normal = self.normal * winding;
        // In screen coordinates, a top edge runs right and a left edge runs up.
        normal.x > 0.0 || (normal.x == 0.0 && normal.y > 0.0)
    }
}

pub(crate) fn covers_sample(weight: f64, top_left: bool) -> bool {
    weight > 0.0 || (weight == 0.0 && top_left)
}

/// Gives the triangles of a flat convex polygon that are in the view, in scene pixels. The
/// clip can cut a corner off, so a triangle can give more than one.
pub(crate) fn visible_triangles<A: Attributes, const N: usize>(
    corners: [ClipVertex<A>; N],
    size: Vec2,
    mut visit: impl FnMut(ScreenTriangle<A>),
) {
    if corners.iter().any(|corner| !corner.clip.is_finite()) {
        return;
    }
    let mut fan = |corners: &[ClipVertex<A>]| {
        for i in 2..corners.len() {
            let triangle = [corners[0], corners[i - 1], corners[i]];
            if let Some(triangle) = ScreenTriangle::project(triangle, size) {
                visit(triangle);
            }
        }
    };
    if corners.iter().all(|corner| corner.inside()) {
        fan(&corners);
    } else {
        fan(&clip_polygon(corners.to_vec()));
    }
}

/// A triangle in scene pixels that is inside the view frustum.
pub(crate) struct ScreenTriangle<A> {
    corners: [ScreenVertex<A>; 3],
    /// The edges opposite to the corners.
    edges: [EdgeEquation; 3],
    area: f64,
    size: Vec2,
}

impl<A: Attributes> ScreenTriangle<A> {
    /// Gives `None` for a triangle that covers no pixel.
    fn project(triangle: [ClipVertex<A>; 3], size: Vec2) -> Option<Self> {
        let [Some(a), Some(b), Some(c)] = triangle.map(|v| ScreenVertex::project(v, size)) else {
            return None;
        };
        let ab = EdgeEquation::new(a.screen, b.screen);
        let bc = EdgeEquation::new(b.screen, c.screen);
        let ca = EdgeEquation::new(c.screen, a.screen);
        let area = ab.at(c.screen.as_dvec2());
        (area.abs() >= f64::from(f32::EPSILON)).then_some(Self {
            corners: [a, b, c],
            edges: [bc, ca, ab],
            area,
            size,
        })
    }

    /// True if the corners go counterclockwise in clip space.
    pub(crate) fn is_counterclockwise(&self) -> bool {
        self.area < 0.0
    }

    /// Visits each pixel whose centre the triangle covers. The top-left rule gives a pixel on
    /// a shared edge to one of the two triangles.
    pub(crate) fn for_each_fragment(&self, mut visit: impl FnMut(Fragment<'_, A>)) {
        let [a, b, c] = &self.corners;
        let min = a.screen.min(b.screen).min(c.screen).floor().max(Vec2::ZERO);
        let max = a.screen.max(b.screen).max(c.screen).ceil().min(self.size);
        let inverse_area = self.area.recip();
        let winding = self.area.signum();
        let [bc, ca, ab] = &self.edges;
        let bc_top_left = bc.is_top_left(winding);
        let ca_top_left = ca.is_top_left(winding);
        let ab_top_left = ab.is_top_left(winding);

        for y in min.y as u32..max.y as u32 {
            for x in min.x as u32..max.x as u32 {
                let point = DVec2::new(f64::from(x) + 0.5, f64::from(y) + 0.5);
                let wa = bc.at(point) * inverse_area;
                let wb = ca.at(point) * inverse_area;
                let wc = ab.at(point) * inverse_area;
                if !covers_sample(wa, bc_top_left)
                    || !covers_sample(wb, ca_top_left)
                    || !covers_sample(wc, ab_top_left)
                {
                    continue;
                }
                // Rounded barycentric weights can sum above one at the far plane.
                let z =
                    (f64::from(a.depth) * wa + f64::from(b.depth) * wb + f64::from(c.depth) * wc)
                        / (wa + wb + wc);
                if !(0.0..=1.0).contains(&z) {
                    continue;
                }
                visit(Fragment {
                    x,
                    y,
                    depth: z as f32,
                    weights: [wa as f32, wb as f32, wc as f32],
                    corners: &self.corners,
                });
            }
        }
    }
}

/// One pixel of a triangle.
pub(crate) struct Fragment<'a, A> {
    pub x: u32,
    pub y: u32,
    /// The depth from 0 to 1.
    pub depth: f32,
    weights: [f32; 3],
    corners: &'a [ScreenVertex<A>; 3],
}

impl<A: Attributes> Fragment<'_, A> {
    /// The perspective-correct values at the pixel.
    pub(crate) fn attributes(&self) -> Option<A> {
        let [a, b, c] = self.corners;
        let [wa, wb, wc] = self.weights;
        let inverse_w = a.inverse_w * wa + b.inverse_w * wb + c.inverse_w * wc;
        (inverse_w > 0.0).then(|| {
            (a.attributes_over_w * wa + b.attributes_over_w * wb + c.attributes_over_w * wc)
                * inverse_w.recip()
        })
    }
}
