use bytemuck::{Pod, Zeroable};
use phi_render::{LocalLightDesc, MAX_FRAME_LIGHTS};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct LocalLightGpu {
    pos_range: [f32; 4],
    color_intensity: [f32; 4],
    spot_direction: [f32; 4],
    spot_scale_offset: [f32; 4],
}

// WebGL2 guarantees uniform blocks of 16 KiB.
const _: () = assert!(std::mem::size_of::<[LocalLightGpu; MAX_FRAME_LIGHTS]>() <= 16 * 1024);

impl From<LocalLightDesc> for LocalLightGpu {
    fn from(light: LocalLightDesc) -> Self {
        let (spot_direction, spot_scale_offset) =
            light
                .spot
                .map_or(([0.0; 4], [0.0; 4]), |(direction, cone)| {
                    (
                        direction.extend(1.0).to_array(),
                        [cone.scale, cone.offset, 0.0, 0.0],
                    )
                });
        Self {
            pos_range: light.position.extend(light.range).to_array(),
            color_intensity: [light.color.r, light.color.g, light.color.b, light.intensity],
            spot_direction,
            spot_scale_offset,
        }
    }
}
