//! Tests the path rule of a sound file that a play takes.

use phi_audio::SoundPath;

#[test]
fn a_sound_path_is_a_wav_or_ogg_file_of_assets() {
    for path in ["assets/sounds/jump.wav", "assets/music/theme.OGG"] {
        let sound = SoundPath::new(path).unwrap();
        assert_eq!(sound.to_string(), path);
        assert_eq!(sound.asset_path().to_string(), path);
    }
}

#[test]
fn a_sound_path_refuses_other_files_with_the_messages_of_a_script_play() {
    for (path, message) in [
        (
            "assets/images/a.png",
            "assets/images/a.png: use a WAV or Ogg file path in assets/",
        ),
        (
            "assets/sounds/a.wav#part",
            "assets/sounds/a.wav#part: use a WAV or Ogg file path in assets/",
        ),
        (
            "sounds/jump.wav",
            "sounds/jump.wav: use a relative path in assets/ with an optional label",
        ),
        (
            "assets/sounds/a.mp3",
            "assets/sounds/a.mp3: Phi supports .glb, .gltf, .png, .jpg, .jpeg, .wav, .ogg, .wesl, .mat and .vfx files",
        ),
    ] {
        let error = SoundPath::new(path).unwrap_err();
        assert_eq!(error.to_string(), message, "{path}");
    }
}
