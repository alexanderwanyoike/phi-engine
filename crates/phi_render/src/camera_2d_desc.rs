use phi_core::{Color, Vec2};
use phi_scene::{CameraClear, LayerMask};

/// The 2D view of a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2DDesc {
    pub position: Vec2,
    /// Half the height of the visible world, in world units.
    pub half_height: f32,
    /// The background of a frame with no meshes.
    pub clear: CameraClear,
    pub layer_mask: LayerMask,
}

impl Camera2DDesc {
    /// The colour that the 2D renderers clear to. They draw no sky for a 2D view, so a sky
    /// clear gives the default 2D colour.
    pub fn clear_color(&self) -> Color {
        match self.clear {
            CameraClear::Color(color) => color,
            CameraClear::Sky => Color::DEEP_VOID,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sky_clear_gives_the_default_2d_colour() {
        let camera = Camera2DDesc {
            position: Vec2::ZERO,
            half_height: 12.0,
            clear: CameraClear::Sky,
            layer_mask: LayerMask::ALL,
        };

        assert_eq!(camera.clear_color(), Color::DEEP_VOID);
    }
}
