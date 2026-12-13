use phi_scene::{Playback, PlayingClip};

fn advance(main: &mut PlayingClip, length: f32, dt: f32) {
    let old = main.time.min(length);
    let delta = f64::from(dt) * f64::from(main.speed);
    if main.looped && length > 0.0 && delta > 0.0 {
        main.time = (f64::from(old) + delta).rem_euclid(f64::from(length)) as f32;
        main.last_step = delta as f32;
    } else {
        main.time = (f64::from(old) + delta).min(f64::from(length)) as f32;
        main.last_step = main.time - old;
    }
}

pub(crate) fn render_time(main: &PlayingClip, length: f32, fraction: f32) -> f32 {
    let time =
        f64::from(main.time.min(length)) - f64::from(1.0 - fraction) * f64::from(main.last_step);
    if main.looped && length > 0.0 && main.last_step > 0.0 {
        time.rem_euclid(f64::from(length)) as f32
    } else {
        time.clamp(0.0, f64::from(length)) as f32
    }
}

/// `length` gives the current asset length of a clip, or `None` while the clip is not loaded.
pub(crate) fn advance_playback(
    playback: &mut Playback,
    dt: f32,
    length: impl Fn(&PlayingClip) -> Option<f32>,
) {
    if let Some(main) = &mut playback.main {
        if let Some(length) = length(main) {
            advance(main, length, dt);
        }
    }
    playback.advance_fades(dt, |playing| {
        if let Some(length) = length(playing) {
            advance(playing, length, dt);
        }
    });
}
