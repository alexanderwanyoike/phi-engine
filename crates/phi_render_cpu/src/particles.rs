use glam::{Vec2, Vec3, Vec4};
use phi_render::FrameDesc;
use phi_scene::{ParticleDraw, ParticleInstance, ParticleLook, ParticleQuadKind, TextureLink};

use crate::{
    cpu_images::CpuImages,
    hdr_image::HdrImage,
    lighting::fog_amount,
    particle_axes::{streak_axes_2d, world_axes},
    particle_quad::{blend_quad, turned_square, ParticleQuad, QuadDraw, QuadLook},
    ribbon_segment::{blend_segment, RibbonCorner},
    ribbons::{segments, side_2d, side_3d},
    scene_2d::View2d,
    scene_3d::Scene3d,
    world_quad::{blend_world_quad, WorldQuad},
    CpuRenderError,
};

/// Draws the 3D particles of the main camera in the order of `draws`, from
/// `ParticleFrame::draws_3d`. A particle behind an opaque mesh does not draw, and no
/// particle writes depth.
pub(crate) fn draw_3d(
    scene: &mut HdrImage,
    scene_3d: &Scene3d,
    frame: &FrameDesc,
    draws: &[(&ParticleDraw, f32)],
    images: &mut CpuImages,
) -> Result<(), CpuRenderError> {
    let camera = frame.camera_3d;
    let size = Vec2::new(scene.width as f32, scene.height as f32);
    let view_projection = camera.view_projection(size.x / size.y);
    let right = camera.view().row(0).truncate();
    let up = camera.view().row(1).truncate();
    let screen = |position: Vec3| {
        let clip = view_projection * position.extend(1.0);
        if !clip.is_finite() || clip.w <= 0.0 {
            return None;
        }
        let ndc = clip.truncate() / clip.w;
        Some(((Vec2::new(ndc.x, -ndc.y) * 0.5 + 0.5) * size, ndc.z))
    };
    let fog_color = Vec3::from(frame.environment.fog_color.to_rgb_array());
    for &(draw, _) in draws {
        let Some(look) = look(frame, images, draw)? else {
            continue;
        };
        let quad_draw = QuadDraw {
            look,
            blend: draw.blend,
            fog_color,
        };
        if draw.quad == ParticleQuadKind::Ribbon {
            let corners = instances(frame, draw).iter().map(|point| {
                let [x, y, z, width] = point.position_size;
                let position = Vec3::new(x, y, z);
                let side = side_3d(point, camera.position, up) * width * 0.5;
                let corner = |across: f32| {
                    let (screen, depth) = screen(position + side * across)?;
                    Some(RibbonCorner {
                        screen,
                        depth,
                        color: color(point, draw),
                        fog: fog_amount(frame, position),
                        u: point.frame_u[1],
                        across,
                    })
                };
                Some([corner(-1.0)?, corner(1.0)?])
            });
            for segment in segments(corners) {
                blend_segment(scene, segment, &quad_draw, |x, y, depth| {
                    depth < scene_3d.depth_at(x, y)
                });
            }
            continue;
        }
        for particle in instances(frame, draw) {
            let [x, y, z, particle_size] = particle.position_size;
            let position = Vec3::new(x, y, z);
            if let Some(axes) = world_axes(draw.quad, particle, camera.position, right) {
                let quad = WorldQuad {
                    centre: position,
                    axes,
                    color: color(particle, draw),
                    frame: particle.frame_u[0],
                };
                blend_world_quad(
                    scene,
                    view_projection,
                    &quad,
                    &quad_draw,
                    |place| fog_amount(frame, place),
                    |x, y, depth| depth < scene_3d.depth_at(x, y),
                );
                continue;
            }
            let Some((centre, depth)) = screen(position) else {
                continue;
            };
            if !(0.0..=1.0).contains(&depth) {
                continue;
            }
            let Some((edge, _)) = screen(position + up * particle_size * 0.5) else {
                continue;
            };
            let quad = ParticleQuad {
                centre,
                axes: turned_square(centre.distance(edge), particle.axis_rotation[3]),
                color: color(particle, draw),
                fog: fog_amount(frame, position),
                frame: particle.frame_u[0],
            };
            blend_quad(scene, &quad, &quad_draw, |x, y| {
                depth < scene_3d.depth_at(x, y)
            });
        }
    }
    Ok(())
}

/// Draws one 2D draw in spawn order, so new particles draw over old ones. 2D particles have
/// no fog, as sprites.
pub(crate) fn draw_2d(
    scene: &mut HdrImage,
    frame: &FrameDesc,
    view: &View2d,
    images: &mut CpuImages,
    draw: &ParticleDraw,
) -> Result<(), CpuRenderError> {
    let Some(look) = look(frame, images, draw)? else {
        return Ok(());
    };
    let quad_draw = QuadDraw {
        look,
        blend: draw.blend,
        fog_color: Vec3::ZERO,
    };
    if draw.quad == ParticleQuadKind::Ribbon {
        let corners = instances(frame, draw).iter().map(|point| {
            let [x, y, _, width] = point.position_size;
            let side = side_2d(point) * width * 0.5;
            let corner = |across: f32| RibbonCorner {
                screen: view.screen(Vec2::new(x, y) + side * across),
                depth: 0.0,
                color: color(point, draw),
                fog: 0.0,
                u: point.frame_u[1],
                across,
            };
            Some([corner(-1.0), corner(1.0)])
        });
        for segment in segments(corners) {
            blend_segment(scene, segment, &quad_draw, |_, _, _| true);
        }
        return Ok(());
    }
    for particle in instances(frame, draw) {
        let [x, y, _, size] = particle.position_size;
        let centre = view.screen(Vec2::new(x, y));
        let streak = (draw.quad == ParticleQuadKind::Velocity)
            .then(|| streak_axes_2d(particle))
            .flatten();
        let axes = match streak {
            Some(world) => {
                world.map(|offset| view.screen(Vec2::new(x, y) + offset.truncate()) - centre)
            }
            None => turned_square(size * 0.5 / view.units_per_pixel, particle.axis_rotation[3]),
        };
        let quad = ParticleQuad {
            centre,
            axes,
            color: color(particle, draw),
            fog: 0.0,
            frame: particle.frame_u[0],
        };
        blend_quad(scene, &quad, &quad_draw, |_, _| true);
    }
    Ok(())
}

fn look<'a>(
    frame: &FrameDesc,
    images: &'a mut CpuImages,
    draw: &ParticleDraw,
) -> Result<Option<QuadLook<'a>>, CpuRenderError> {
    Ok(match draw.look {
        ParticleLook::Shape(shape) => Some(QuadLook::Shape(shape)),
        // Basic draws no render textures.
        ParticleLook::Image(TextureLink::Render(_), _) => None,
        ParticleLook::Image(TextureLink::Image(handle), filter) => images
            .full_region(&frame.assets.images, handle)?
            .map(|region| QuadLook::Image(region, filter, draw.flipbook.unwrap_or([1, 1]))),
    })
}

fn instances<'a>(frame: &'a FrameDesc, draw: &ParticleDraw) -> &'a [ParticleInstance] {
    &frame.particles.draws.instances[draw.instances.start as usize..draw.instances.end as usize]
}

fn color(particle: &ParticleInstance, draw: &ParticleDraw) -> Vec4 {
    let [r, g, b, a] = particle.color;
    Vec4::new(r * draw.emissive, g * draw.emissive, b * draw.emissive, a)
}
