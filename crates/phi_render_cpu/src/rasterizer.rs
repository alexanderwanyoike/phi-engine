use glam::{DVec2, Vec2, Vec3};

use crate::{
    clip::{clip_triangle, ClipVertex},
    hdr_image::HdrImage,
    lighting::Lighting,
};

#[derive(Clone, Copy)]
pub(crate) struct ScreenVertex {
    screen: Vec2,
    depth: f32,
    inverse_w: f32,
    position_over_w: Vec3,
    normal_over_w: Vec3,
}

impl ScreenVertex {
    #[inline]
    pub(crate) fn project(vertex: ClipVertex, size: Vec2) -> Option<Self> {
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
            position_over_w: vertex.position * inverse_w,
            normal_over_w: vertex.normal * inverse_w,
        })
    }
}

/// Pre-classified vertex built once per mesh vertex so shared triangle vertices skip
/// redundant outcode, finiteness, and perspective-projection work.
#[derive(Clone, Copy)]
pub(crate) struct PreparedVertex {
    pub clip: ClipVertex,
    pub screen: Option<ScreenVertex>,
    pub outcode: u8,
    pub finite: bool,
}

impl PreparedVertex {
    #[inline]
    pub(crate) fn new(clip: ClipVertex, size: Vec2) -> Self {
        let finite = clip.clip.is_finite();
        let outcode = if finite { clip.outcode() } else { 0 };
        let screen = if finite && outcode == 0 {
            ScreenVertex::project(clip, size)
        } else {
            None
        };
        Self {
            clip,
            screen,
            outcode,
            finite,
        }
    }
}

#[inline]
pub(crate) fn draw_prepared_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [PreparedVertex; 3],
    lighting: &Lighting,
    mirrored: bool,
) {
    if !triangle[0].finite || !triangle[1].finite || !triangle[2].finite {
        return;
    }
    let oc0 = triangle[0].outcode;
    let oc1 = triangle[1].outcode;
    let oc2 = triangle[2].outcode;
    if (oc0 & oc1 & oc2) != 0 {
        return;
    }
    let any_out = oc0 | oc1 | oc2;
    if any_out == 0 {
        if let [Some(a), Some(b), Some(c)] =
            [triangle[0].screen, triangle[1].screen, triangle[2].screen]
        {
            draw_screen_triangle(scene, depth, [a, b, c], lighting, mirrored);
        }
    } else {
        let polygon = clip_triangle(
            [triangle[0].clip, triangle[1].clip, triangle[2].clip],
            any_out,
        );
        let verts = polygon.as_slice();
        for i in 2..verts.len() {
            draw_clipped_triangle(
                scene,
                depth,
                [verts[0], verts[i - 1], verts[i]],
                lighting,
                mirrored,
            );
        }
    }
}

#[cfg(test)]
pub(crate) fn draw_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex; 3],
    lighting: &Lighting,
    mirrored: bool,
) {
    if triangle.iter().any(|v| !v.clip.is_finite()) {
        return;
    }
    let oc0 = triangle[0].outcode();
    let oc1 = triangle[1].outcode();
    let oc2 = triangle[2].outcode();
    if (oc0 & oc1 & oc2) != 0 {
        return;
    }
    let any_out = oc0 | oc1 | oc2;
    if any_out == 0 {
        draw_clipped_triangle(scene, depth, triangle, lighting, mirrored);
    } else {
        let polygon = clip_triangle(triangle, any_out);
        let verts = polygon.as_slice();
        for i in 2..verts.len() {
            draw_clipped_triangle(
                scene,
                depth,
                [verts[0], verts[i - 1], verts[i]],
                lighting,
                mirrored,
            );
        }
    }
}

struct EdgeEquation {
    normal: DVec2,
    constant: f64,
}

impl EdgeEquation {
    fn new(a: Vec2, b: Vec2) -> Self {
        let (a, b) = (a.as_dvec2(), b.as_dvec2());
        // As in Mesa llvmpipe, shared endpoints give opposite coefficients when reversed.
        // Double precision keeps cancellation small for thin triangles far from the origin.
        Self {
            normal: DVec2::new(a.y - b.y, b.x - a.x),
            constant: a.perp_dot(b),
        }
    }

    #[inline]
    fn at(&self, point: DVec2) -> f64 {
        self.normal.dot(point) + self.constant
    }

    fn is_top_left(&self, winding: f64) -> bool {
        let normal = self.normal * winding;
        // In screen coordinates, a top edge runs right and a left edge runs up.
        normal.x > 0.0 || (normal.x == 0.0 && normal.y > 0.0)
    }

    /// Narrows `[x_start, x_end)` to pixels that can satisfy `edge(x + 0.5, py) * winding >= 0`,
    /// padded conservatively by one pixel on each side so exact coverage tests remain bit-identical.
    #[inline]
    fn clip_span(&self, winding: f64, row_const: f64, x_start: &mut u32, x_end: &mut u32) {
        let m = self.normal.x * winding;
        let c = row_const * winding;
        if m > 0.0 {
            let x_min = (-c / m - 0.5).floor() - 1.0;
            if x_min > f64::from(*x_start) {
                *x_start = x_min.min(f64::from(*x_end)) as u32;
            }
        } else if m < 0.0 {
            let x_max = (-c / m - 0.5).ceil() + 1.0;
            if x_max <= f64::from(*x_start) {
                *x_end = *x_start;
            } else if x_max < f64::from(*x_end) {
                *x_end = x_max as u32;
            }
        } else if c < 0.0 {
            *x_end = *x_start;
        }
    }
}

#[inline]
fn covers_sample(weight: f64, top_left: bool) -> bool {
    weight > 0.0 || (weight == 0.0 && top_left)
}

fn draw_clipped_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex; 3],
    lighting: &Lighting,
    mirrored: bool,
) {
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let [Some(a), Some(b), Some(c)] = triangle.map(|v| ScreenVertex::project(v, size)) else {
        return;
    };
    draw_screen_triangle(scene, depth, [a, b, c], lighting, mirrored);
}

fn draw_screen_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    [a, b, c]: [ScreenVertex; 3],
    lighting: &Lighting,
    mirrored: bool,
) {
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let ab = EdgeEquation::new(a.screen, b.screen);
    let bc = EdgeEquation::new(b.screen, c.screen);
    let ca = EdgeEquation::new(c.screen, a.screen);
    let area = ab.at(c.screen.as_dvec2());
    if area.abs() < f64::from(f32::EPSILON) {
        return;
    }
    let front = (area < 0.0) != mirrored;
    if !front && !lighting.double_sided {
        return;
    }
    let min = a.screen.min(b.screen).min(c.screen).floor().max(Vec2::ZERO);
    let max = a.screen.max(b.screen).max(c.screen).ceil().min(size);
    let min_x = min.x as u32;
    let max_x = max.x as u32;
    let min_y = min.y as u32;
    let max_y = max.y as u32;
    if min_x >= max_x || min_y >= max_y {
        return;
    }

    let inverse_area = area.recip();
    let winding = area.signum();
    let ab_top_left = ab.is_top_left(winding);
    let bc_top_left = bc.is_top_left(winding);
    let ca_top_left = ca.is_top_left(winding);

    let a_depth = f64::from(a.depth);
    let b_depth = f64::from(b.depth);
    let c_depth = f64::from(c.depth);
    let normal_sign = if front { 1.0 } else { -1.0 };
    let a_norm = a.normal_over_w * normal_sign;
    let b_norm = b.normal_over_w * normal_sign;
    let c_norm = c.normal_over_w * normal_sign;
    let width = scene.width as usize;

    for y in min_y..max_y {
        let py = f64::from(y) + 0.5;
        let bc_row = bc.normal.y * py + bc.constant;
        let ca_row = ca.normal.y * py + ca.constant;
        let ab_row = ab.normal.y * py + ab.constant;

        let mut x_start = min_x;
        let mut x_end = max_x;
        bc.clip_span(winding, bc_row, &mut x_start, &mut x_end);
        if x_start >= x_end {
            continue;
        }
        ca.clip_span(winding, ca_row, &mut x_start, &mut x_end);
        if x_start >= x_end {
            continue;
        }
        ab.clip_span(winding, ab_row, &mut x_start, &mut x_end);
        if x_start >= x_end {
            continue;
        }

        let row_offset = y as usize * width;
        for x in x_start..x_end {
            let px = f64::from(x) + 0.5;
            let wa = (bc.normal.x * px + bc_row) * inverse_area;
            if !covers_sample(wa, bc_top_left) {
                continue;
            }
            let wb = (ca.normal.x * px + ca_row) * inverse_area;
            if !covers_sample(wb, ca_top_left) {
                continue;
            }
            let wc = (ab.normal.x * px + ab_row) * inverse_area;
            if !covers_sample(wc, ab_top_left) {
                continue;
            }
            // Rounded barycentric weights can sum above one at the far plane.
            let z = (a_depth * wa + b_depth * wb + c_depth * wc) / (wa + wb + wc);
            if !(0.0..=1.0).contains(&z) {
                continue;
            }
            let z = z as f32;
            let index = row_offset + x as usize;
            if z >= depth[index] {
                continue;
            }
            let (wa, wb, wc) = (wa as f32, wb as f32, wc as f32);
            // Interpolate world position and normal instead of light at the vertices.
            // Large ground triangles then receive small point lights without subdivision.
            let inverse_w = a.inverse_w * wa + b.inverse_w * wb + c.inverse_w * wc;
            if inverse_w <= 0.0 {
                continue;
            }
            let w = inverse_w.recip();
            let position =
                (a.position_over_w * wa + b.position_over_w * wb + c.position_over_w * wc) * w;
            let normal = (a_norm * wa + b_norm * wb + c_norm * wc) * w;
            depth[index] = z;
            scene.pixels[index] = lighting.shade(position, normal);
        }
    }
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec4};
    use phi_core::{Color, World};
    use phi_render::{FrameDesc, LightList};
    use phi_scene::Material3D;

    use super::*;

    fn vertex(x: f32, y: f32, z: f32) -> ClipVertex {
        ClipVertex {
            clip: Vec4::new(x, y, z, 1.0),
            position: Vec3::ZERO,
            normal: Vec3::Y,
        }
    }

    #[test]
    fn adjacent_triangles_cover_their_shared_edge() {
        let mut scene = HdrImage::new(100, 100).expect("100 by 100 scene must fit");
        let mut depth = vec![f32::INFINITY; scene.pixels.len()];
        let frame = FrameDesc::extract(&World::new());
        let lights = LightList::default();
        let material = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::WHITE, 1.0)
        };
        let lighting = Lighting::new(&frame, &lights, &material);
        let a = vertex(-0.7864881, 0.9864881, 0.5);
        let b = vertex(0.8075377, -0.6075377, 0.5);

        draw_triangle(
            &mut scene,
            &mut depth,
            [a, b, vertex(0.9, 0.9, 0.5)],
            &lighting,
            false,
        );
        draw_triangle(
            &mut scene,
            &mut depth,
            [b, a, vertex(-0.9, -0.9, 0.5)],
            &lighting,
            false,
        );

        assert!(
            scene.at(54, 44).x > 0.0,
            "one of the triangles must cover pixel (54, 44) on their shared edge"
        );
    }

    #[test]
    fn adjacent_triangles_cover_their_shared_edge_after_clipping() {
        let frame = FrameDesc::extract(&World::new());
        let lights = LightList::default();
        let material = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::WHITE, 1.0)
        };
        let lighting = Lighting::new(&frame, &lights, &material);
        let near = [
            vertex(-0.82718235, -0.82718235, -0.7641447),
            vertex(0.8087055, 0.8087055, 0.44477847),
            vertex(0.9, -0.9, 0.4),
            vertex(-0.9, 0.9, 0.4),
        ];
        let left = [
            vertex(-1.0728798, -0.97287977, 0.5),
            vertex(0.09261072, 0.19261072, 0.5),
            vertex(0.4, 0.6, 0.5),
            vertex(0.4, 0.1, 0.5),
        ];

        let covered = [(near, (62, 37)), (left, (2, 92))].map(|([a, b, c, d], (x, y))| {
            let mut scene = HdrImage::new(100, 100).expect("100 by 100 scene must fit");
            let mut depth = vec![f32::INFINITY; scene.pixels.len()];
            draw_triangle(&mut scene, &mut depth, [a, b, c], &lighting, false);
            draw_triangle(&mut scene, &mut depth, [b, a, d], &lighting, false);
            scene.at(x, y).x > 0.0
        });

        assert_eq!(
            covered,
            [true, true],
            "shared edges at the near and left planes"
        );
    }

    #[test]
    fn a_near_clip_edge_on_a_sample_row_keeps_its_coverage() {
        let mut scene = HdrImage::new(100, 100).expect("100 by 100 scene must fit");
        let mut depth = vec![f32::INFINITY; scene.pixels.len()];
        let frame = FrameDesc::extract(&World::new());
        let lights = LightList::default();
        let material = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::WHITE, 1.0)
        };
        let lighting = Lighting::new(&frame, &lights, &material);
        let triangle = [
            vertex(-0.6, -0.01, 0.3),
            vertex(0.6, -0.01, 0.3),
            vertex(0.0, 0.09, -0.2),
        ];

        draw_triangle(&mut scene, &mut depth, triangle, &lighting, false);

        assert!(scene.at(50, 48).x > 0.0, "sample inside the triangle");
        assert!(scene.at(50, 47).x > 0.0, "sample on the near clip edge");
    }

    #[test]
    fn a_far_clip_edge_on_a_sample_row_keeps_its_coverage() {
        let frame = FrameDesc::extract(&World::new());
        let lights = LightList::default();
        let material = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::WHITE, 1.0)
        };
        let lighting = Lighting::new(&frame, &lights, &material);
        let unit_w = [
            vertex(-0.6, -0.01, 0.0035),
            vertex(0.6, -0.01, 0.0035),
            vertex(0.0, 0.09, 1.6643333),
        ];
        let projection = Mat4::perspective_rh(std::f32::consts::FRAC_PI_2, 1.0, 0.1, 200.0);
        let perspective = [
            Vec3::new(-60.0, -1.0, -100.0),
            Vec3::new(60.0, -1.0, -100.0),
            Vec3::new(0.0, 14.720349, -242.9),
        ]
        .map(|position| ClipVertex {
            clip: projection * position.extend(1.0),
            position,
            normal: Vec3::Y,
        });

        let covered = [unit_w, perspective].map(|triangle| {
            let mut scene = HdrImage::new(100, 100).expect("100 by 100 scene must fit");
            let mut depth = vec![f32::INFINITY; scene.pixels.len()];
            draw_triangle(&mut scene, &mut depth, triangle, &lighting, false);
            assert!(scene.at(50, 48).x > 0.0, "sample inside the triangle");
            scene.at(50, 47).x > 0.0
        });

        assert_eq!(
            covered,
            [true, true],
            "far clip edge at unit w and in perspective"
        );
    }

    #[test]
    fn a_sample_inside_the_far_plane_keeps_its_coverage() {
        let mut scene = HdrImage::new(64, 64).expect("64 by 64 scene must fit");
        let mut depth = vec![f32::INFINITY; scene.pixels.len()];
        let frame = FrameDesc::extract(&World::new());
        let lights = LightList::default();
        let material = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::WHITE, 1.0)
        };
        let lighting = Lighting::new(&frame, &lights, &material);
        let triangle = [
            vertex(-0.75, 0.5, 1.0),
            vertex(0.75, 0.4375, 1.0),
            vertex(-0.6875, 0.875, 1.0_f32.next_down()),
        ];

        draw_triangle(&mut scene, &mut depth, triangle, &lighting, false);

        assert!(scene.at(26, 16).x > 0.0, "sample inside the far plane");
    }

    #[test]
    fn the_top_left_rule_assigns_the_shared_edge_in_both_windings() {
        let frame = FrameDesc::extract(&World::new());
        let lights = LightList::default();
        let red = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::rgb(1.0, 0.0, 0.0), 1.0)
        };
        let green = Material3D {
            double_sided: true,
            ..Material3D::emissive(Color::rgb(0.0, 1.0, 0.0), 1.0)
        };
        let lighting = [
            Lighting::new(&frame, &lights, &red),
            Lighting::new(&frame, &lights, &green),
        ];
        let a = vertex(-0.75, 0.75, 0.5);
        let b = vertex(0.25, -0.25, 0.5);
        let c = vertex(0.25, 0.75, 0.5);
        let d = vertex(-0.75, -0.25, 0.5);

        for reverse_winding in [false, true] {
            for order in [[0, 1], [1, 0]] {
                let mut scene = HdrImage::new(4, 4).expect("4 by 4 scene must fit");
                let mut depth = vec![f32::INFINITY; scene.pixels.len()];
                let triangles = [[a, b, c], [b, a, d]];
                for index in order {
                    let mut triangle = triangles[index];
                    if reverse_winding {
                        triangle.swap(0, 1);
                    }
                    draw_triangle(&mut scene, &mut depth, triangle, &lighting[index], false);
                }
                let pixel = scene.at(1, 1);
                assert!(
                    pixel.x > pixel.y,
                    "red must own the edge with order {order:?} and reversed winding {reverse_winding}: {pixel:?}"
                );
            }
        }
    }
}
