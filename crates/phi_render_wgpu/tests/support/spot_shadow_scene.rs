use phi_render::{FrameDesc, SpotCone, SpotLightDesc};
use phi_scene::LayerMask;

use super::point_shadow_scene;

pub fn frame(shadows: bool) -> FrameDesc {
    let mut frame = point_shadow_scene::frame(false);
    let lamp = frame.point_lights.pop().unwrap();
    frame.spot_lights.push(SpotLightDesc {
        position: lamp.position,
        direction: (-lamp.position).normalize(),
        color: lamp.color,
        intensity: lamp.intensity,
        range: lamp.range(),
        cone: SpotCone::new(0.4, 0.9),
        shadows,
        shadow_depth_bias: 0.02,
        shadow_normal_bias: 1.8,
        shadow_caster_mask: LayerMask::ALL,
    });
    frame
}
