use phi_scene::ParticleFlipbook;

/// The flipbook frame of a particle of the given age, from its first frame. With `fps`, the
/// frames loop at that rate. With no `fps`, they play once over the life of the particle, as
/// the frame of bevy_enoki 0.8.0 `crates/enoki2d/src/update.rs` (MIT).
pub(crate) fn flipbook_frame(
    flipbook: &ParticleFlipbook,
    first: f32,
    age: f32,
    lifetime: f32,
) -> f32 {
    let frames = flipbook.frames() as f32;
    let played = match flipbook.fps {
        Some(fps) => (age * fps).floor(),
        None => (age / lifetime * frames).floor().min(frames - 1.0),
    };
    (first + played) % frames
}
