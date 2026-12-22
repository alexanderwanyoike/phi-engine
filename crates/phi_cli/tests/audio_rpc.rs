use std::process::Command;

#[test]
fn audio_commands_accept_the_documented_arguments() {
    let project = std::env::temp_dir().join(format!("phi-cli-audio-{}", std::process::id()));
    for args in [
        vec!["audio-state"],
        vec![
            "audio-play",
            "assets/sounds/theme.ogg",
            "--bus",
            "music",
            "--volume",
            "0.8",
            "--loop",
            "--fade-in",
            "2",
        ],
        vec!["audio-play", "assets/sounds/jump.wav"],
        vec!["audio-stop", "3", "--fade", "0.5"],
        vec!["audio-sound-volume", "3", "0.25", "--seconds", "1"],
        vec!["audio-volume", "0.5"],
        vec!["audio-bus", "music", "--volume", "0.5", "--seconds", "1"],
        vec!["audio-bus", "music", "--mute"],
        vec!["audio-bus", "music", "--unmute"],
        vec!["audio-stop-bus", "music", "--fade", "1"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .args(["rpc", "--project"])
            .arg(&project)
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success());
        assert!(stderr.contains("No game uses RPC"), "{args:?}: {stderr}");
    }
}

#[test]
fn invalid_audio_arguments_are_refused_before_connecting() {
    for args in [
        vec!["audio-state", "extra"],
        vec!["audio-play"],
        vec!["audio-play", "assets/images/a.png"],
        vec!["audio-play", "sounds/jump.wav"],
        vec!["audio-play", "assets/sounds/jump.wav", "--volume", "-1"],
        vec!["audio-play", "assets/sounds/jump.wav", "--volume", "NaN"],
        vec!["audio-play", "assets/sounds/jump.wav", "--bus", "Music Bus"],
        vec!["audio-play", "assets/sounds/jump.wav", "--loop", "--loop"],
        vec!["audio-play", "assets/sounds/jump.wav", "--fade-in"],
        vec!["audio-stop"],
        vec!["audio-stop", "no-id"],
        vec!["audio-stop", "3", "--fade", "-1"],
        vec!["audio-sound-volume", "3"],
        vec!["audio-sound-volume", "3", "loud"],
        vec!["audio-volume"],
        vec!["audio-volume", "-0.5"],
        vec!["audio-volume", "0.5", "extra"],
        vec!["audio-bus"],
        vec!["audio-bus", "music", "--mute", "--unmute"],
        vec!["audio-bus", "music", "--seconds", "inf"],
        vec!["audio-bus", "music"],
        vec!["audio-bus", "music", "--seconds", "2"],
        vec!["audio-bus", "music", "--mute", "--seconds", "2"],
        vec!["audio-stop-bus"],
        vec!["audio-stop-bus", "music", "extra"],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_phi"))
            .arg("rpc")
            .args(&args)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?}");
        assert!(
            stderr.contains("invalid RPC command or argument"),
            "{args:?}: {stderr}"
        );
    }
}
