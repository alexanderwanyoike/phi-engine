use glam::{DVec2, Vec2, Vec3};

use crate::{
    clip::{clip_triangle, ClipVertex},
    hdr_image::HdrImage,
    lighting::Lighting,
};

#[derive(Clone, Copy)]
struct ScreenVertex {
    screen: Vec2,
    depth: f32,
    inverse_w: f32,
    position_over_w: Vec3,
    normal_over_w: Vec3,
}

impl ScreenVertex {
    fn project(vertex: ClipVertex, size: Vec2) -> Option<Self> {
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

pub(crate) fn draw_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex; 3],
    lighting: &Lighting<'_>,
    mirrored: bool,
) {
    if triangle.iter().any(|v| !v.clip.is_finite()) {
        return;
    }
    if triangle.iter().copied().all(ClipVertex::inside) {
        draw_clipped_triangle(scene, depth, triangle, lighting, mirrored);
    } else {
        let polygon = clip_triangle(triangle);
        for i in 2..polygon.len() {
            draw_clipped_triangle(
                scene,
                depth,
                [polygon[0], polygon[i - 1], polygon[i]],
                lighting,
                mirrored,
            );
        }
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

fn draw_clipped_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex; 3],
    lighting: &Lighting<'_>,
    mirrored: bool,
) {
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let [Some(a), Some(b), Some(c)] = triangle.map(|v| ScreenVertex::project(v, size)) else {
        return;
    };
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
    let inverse_area = area.recip();
    let winding = area.signum();
    let ab_top_left = ab.is_top_left(winding);
    let bc_top_left = bc.is_top_left(winding);
    let ca_top_left = ca.is_top_left(winding);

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
            let z = (f64::from(a.depth) * wa + f64::from(b.depth) * wb + f64::from(c.depth) * wc)
                / (wa + wb + wc);
            if !(0.0..=1.0).contains(&z) {
                continue;
            }
            let z = z as f32;
            let index = y as usize * scene.width as usize + x as usize;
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
            let position =
                (a.position_over_w * wa + b.position_over_w * wb + c.position_over_w * wc)
                    / inverse_w;
            let normal =
                (a.normal_over_w * wa + b.normal_over_w * wb + c.normal_over_w * wc) / inverse_w;
            depth[index] = z;
            scene.pixels[index] = lighting.shade(position, if front { normal } else { -normal });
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
