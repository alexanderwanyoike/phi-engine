use phi_core::{Color, Vec3};
use phi_scene::{DebugLine3D, DebugLines};
use rapier3d::math::Vector;
use rapier3d::pipeline::{
    DebugColor, DebugRenderBackend, DebugRenderMode, DebugRenderObject, DebugRenderPipeline,
    DebugRenderStyle, PhysicsWorld,
};

pub(crate) struct ColliderDebug3D {
    pipeline: DebugRenderPipeline,
}

impl Default for ColliderDebug3D {
    fn default() -> Self {
        Self {
            pipeline: DebugRenderPipeline::new(
                DebugRenderStyle::default(),
                DebugRenderMode::COLLIDER_SHAPES,
            ),
        }
    }
}

impl ColliderDebug3D {
    pub fn write(&mut self, rapier: &PhysicsWorld, lines: &mut DebugLines) {
        lines.lines_3d.clear();
        rapier.debug_render(&mut self.pipeline, &mut LineCollector(lines));
    }
}

struct LineCollector<'a>(&'a mut DebugLines);

impl DebugRenderBackend for LineCollector<'_> {
    fn draw_line(
        &mut self,
        _: DebugRenderObject<'_>,
        start: Vector,
        end: Vector,
        color: DebugColor,
    ) {
        self.0.lines_3d.push(DebugLine3D {
            start: Vec3::from_array(start.to_array()),
            end: Vec3::from_array(end.to_array()),
            color: linear_colour(color),
        });
    }
}

fn linear_colour([hue, saturation, lightness, opacity]: DebugColor) -> Color {
    // Rapier gives CSS HSL values. The scene uses linear RGB.
    let amplitude = saturation * lightness.min(1.0 - lightness);
    let channel = |offset: f32| {
        let phase = (offset + hue / 30.0).rem_euclid(12.0);
        let srgb = lightness - amplitude * (phase - 3.0).min(9.0 - phase).clamp(-1.0, 1.0);
        if srgb <= 0.04045 {
            srgb / 12.92
        } else {
            ((srgb + 0.055) / 1.055).powf(2.4)
        }
    };
    Color::rgba(channel(0.0), channel(8.0), channel(4.0), opacity)
}
