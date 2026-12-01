use crate::SoundEffect;

/// Synthesizes crisp mono PCM samples at 44.1 kHz for built-in procedural arcade SFX.
pub fn synthesize_sfx(sfx: SoundEffect) -> Vec<f32> {
    const SR: f32 = 44_100.0;
    let (dur, f0, f1, noise_mix) = match sfx {
        SoundEffect::Shoot => (0.09, 980.0, 240.0, 0.08),
        SoundEffect::Hit => (0.07, 320.0, 110.0, 0.35),
        SoundEffect::Explosion => (0.24, 180.0, 38.0, 0.72),
        SoundEffect::Pickup => (0.14, 520.0, 1240.0, 0.0),
        SoundEffect::Dash => (0.13, 280.0, 740.0, 0.25),
        SoundEffect::LevelUp => (0.30, 440.0, 1320.0, 0.0),
        SoundEffect::Jump => (0.14, 240.0, 620.0, 0.05),
    };

    let count = (SR * dur) as usize;
    let mut out = Vec::with_capacity(count);
    let mut phase = 0.0f32;
    let mut seed = 0x1234_5678u32;

    for i in 0..count {
        let t = i as f32 / count as f32;
        let freq = f0 + (f1 - f0) * t;
        phase += std::f32::consts::TAU * freq / SR;

        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        let noise = ((seed as f32 / u32::MAX as f32) * 2.0) - 1.0;

        let tone = phase.sin() * 0.6 + (phase * 2.0).sin() * 0.25;
        let env = (1.0 - t).powf(1.8);
        let sample = (tone * (1.0 - noise_mix) + noise * noise_mix) * env * 0.25;
        out.push(sample);
    }
    out
}
