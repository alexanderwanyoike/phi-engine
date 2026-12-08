use std::error::Error;
use std::path::Path;

use phi_audio::{synthesize_sfx, SoundEffect};

fn main() -> Result<(), Box<dyn Error>> {
    use SoundEffect::{Dash, Explosion, Hit, Jump, LevelUp, Pickup, Shoot};

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let projects: &[(&str, &[SoundEffect])] = &[
        (
            "examples/lampwarden",
            &[Dash, Explosion, Hit, LevelUp, Pickup],
        ),
        (
            "examples/neon_survivors",
            &[Dash, Explosion, Hit, LevelUp, Pickup, Shoot],
        ),
        (
            "examples/crystal_runner_3d",
            &[Dash, Hit, Jump, LevelUp, Pickup],
        ),
        ("templates/2d", &[Shoot]),
        ("templates/3d", &[Jump]),
    ];

    for (project, effects) in projects {
        let folder = root.join(project).join("assets/sounds");
        std::fs::create_dir_all(&folder)?;
        for &effect in *effects {
            let name = match effect {
                Dash => "dash",
                Explosion => "explosion",
                Hit => "hit",
                Jump => "jump",
                LevelUp => "level_up",
                Pickup => "pickup",
                Shoot => "shoot",
            };
            let spec = hound::WavSpec {
                channels: 1,
                sample_rate: 44_100,
                bits_per_sample: 16,
                sample_format: hound::SampleFormat::Int,
            };
            let mut writer = hound::WavWriter::create(folder.join(format!("{name}.wav")), spec)?;
            for sample in synthesize_sfx(effect) {
                writer
                    .write_sample((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16)?;
            }
            writer.finalize()?;
        }
    }
    Ok(())
}
