use std::ops::{Add, Mul};

use glam::{Vec2, Vec3};

use crate::{
    clip::ClipVertex, hdr_image::HdrImage, lighting::Lighting, screen_triangle::visible_triangles,
};

/// The world place and normal of a mesh vertex.
#[derive(Clone, Copy)]
pub(crate) struct SurfacePoint {
    pub position: Vec3,
    pub normal: Vec3,
}

impl Add for SurfacePoint {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            position: self.position + other.position,
            normal: self.normal + other.normal,
        }
    }
}

impl Mul<f32> for SurfacePoint {
    type Output = Self;

    fn mul(self, factor: f32) -> Self {
        Self {
            position: self.position * factor,
            normal: self.normal * factor,
        }
    }
}

pub(crate) fn draw_triangle(
    scene: &mut HdrImage,
    depth: &mut [f32],
    triangle: [ClipVertex<SurfacePoint>; 3],
    lighting: &Lighting<'_>,
    mirrored: bool,
) {
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    visible_triangles(triangle, size, |triangle| {
        let front = triangle.is_counterclockwise() != mirrored;
        if !front && !lighting.double_sided {
            return;
        }
        triangle.for_each_fragment(|fragment| {
            let index = fragment.y as usize * scene.width as usize + fragment.x as usize;
            if fragment.depth >= depth[index] {
                return;
            }
            // Interpolate world position and normal instead of light at the vertices.
            // Large ground triangles then receive small point lights without subdivision.
            let Some(SurfacePoint { position, normal }) = fragment.attributes() else {
                return;
            };
            depth[index] = fragment.depth;
            scene.pixels[index] = lighting.shade(position, if front { normal } else { -normal });
        });
    });
}

#[cfg(test)]
mod tests {
    use glam::{Mat4, Vec4};
    use phi_core::{Color, World};
    use phi_render::{FrameDesc, LightList};
    use phi_scene::Material3D;

    use super::*;

    fn vertex(x: f32, y: f32, z: f32) -> ClipVertex<SurfacePoint> {
        ClipVertex {
            clip: Vec4::new(x, y, z, 1.0),
            attributes: SurfacePoint {
                position: Vec3::ZERO,
                normal: Vec3::Y,
            },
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
            attributes: SurfacePoint {
                position,
                normal: Vec3::Y,
            },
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
