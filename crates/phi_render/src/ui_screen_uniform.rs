use bytemuck::{Pod, Zeroable};

/// The size of the output picture in pixels, for the `Screen` uniform of `shaders/ui_shapes.wesl`.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(crate) struct UiScreenUniform {
    size: [f32; 2],
    _pad: [f32; 2],
}

impl UiScreenUniform {
    pub(crate) fn new((width, height): (u32, u32)) -> Self {
        Self {
            size: [width as f32, height as f32],
            _pad: [0.0; 2],
        }
    }
}
