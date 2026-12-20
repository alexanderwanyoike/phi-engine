use glam::Vec3;
use phi_render::FrameDesc;

use crate::hdr_image::HdrImage;

/// Draws the gradient sky of the frame, from the zenith at the top to the horizon.
pub(crate) fn draw(scene: &mut HdrImage, frame: &FrameDesc) {
    let environment = &frame.environment;
    let zenith = Vec3::from(environment.sky_zenith.to_rgb_array());
    let horizon = Vec3::from(environment.sky_horizon.to_rgb_array());
    let glow = Vec3::from(environment.sky_horizon_glow.to_rgb_array());
    for y in 0..scene.height {
        let v = (y as f32 + 0.5) / scene.height as f32;
        let curve = (1.0 - v).clamp(0.0, 1.0).powf(0.65);
        let band = (-(v - 0.52).abs() * 7.5).exp();
        let color = horizon.lerp(zenith, curve) + glow * band;
        let start = y as usize * scene.width as usize;
        scene.pixels[start..start + scene.width as usize].fill(color);
    }
}
