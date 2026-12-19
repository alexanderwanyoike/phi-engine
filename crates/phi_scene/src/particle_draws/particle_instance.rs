/// One particle in world space, in the layout of the instance buffer.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ParticleInstance {
    /// The world position and the size.
    pub position_size: [f32; 4],
    /// Linear colour, from the gradient times `alpha` times the tint.
    pub color: [f32; 4],
    /// The stretch axis and the rotation in radians. A `velocity` draw gives the world
    /// velocity times `stretch` as the axis, and other draws give 0.
    pub axis_rotation: [f32; 4],
    /// The flipbook frame and the ribbon `u`. The ribbon `u` is 0 until the ribbon draws come.
    pub frame_u: [f32; 4],
}
