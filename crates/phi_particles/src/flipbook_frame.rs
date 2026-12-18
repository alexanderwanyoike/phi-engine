use phi_scene::ParticleFlipbook;

/// The flipbook frame of a particle at the life fraction `life`, as the frame of
/// bevy_enoki 0.8.0 `crates/enoki2d/src/update.rs` (MIT).
pub(crate) fn flipbook_frame(flipbook: &ParticleFlipbook, life: f32) -> f32 {
    let frames = flipbook.frames() as f32;
    (life * frames).floor().min(frames - 1.0)
}
