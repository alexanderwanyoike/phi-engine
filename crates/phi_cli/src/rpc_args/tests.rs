use super::*;
use crate::flags::split_words;

/// `rpc_command` with the arguments split as `phi rpc` splits them.
fn rpc_command(
    command: &str,
    args: &[&str],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    super::rpc_command(command, &split_words(args))
}

#[test]
fn render_stats_command_uses_the_rpc_method() {
    assert_eq!(
        rpc_request("render-stats", None).ok(),
        Some(("render.stats", json!({})))
    );
    assert!(rpc_request("render-stats", Some("extra")).is_err());
}

#[test]
fn fonts_command_uses_the_ui_fonts_method() {
    assert_eq!(rpc_command("fonts", &[]).unwrap(), ("ui.fonts", json!({})));
    assert!(rpc_command("fonts", &["extra"]).is_err());
}

#[test]
fn render_textures_command_uses_the_rpc_method() {
    assert_eq!(
        rpc_command("render-textures", &[]).unwrap(),
        ("render.textures", json!({}))
    );
    assert!(rpc_command("render-textures", &["extra"]).is_err());
}

#[test]
fn capture_command_can_select_a_named_texture() {
    for (args, params) in [
        (vec![], json!({})),
        (vec!["main.png"], json!({"file_name":"main.png"})),
        (
            vec!["--render-texture=--map"],
            json!({"render_texture":"--map"}),
        ),
        (
            vec!["--render-texture=map"],
            json!({"render_texture":"map"}),
        ),
        (
            vec!["--render-texture", "map"],
            json!({"render_texture":"map"}),
        ),
        (
            vec!["map.png", "--render-texture", "map"],
            json!({"file_name":"map.png","render_texture":"map"}),
        ),
        (
            vec!["--render-texture", "map", "map.png"],
            json!({"file_name":"map.png","render_texture":"map"}),
        ),
    ] {
        assert_eq!(
            rpc_command("capture", &args).unwrap(),
            ("render.capture", params)
        );
    }
    for args in [
        vec!["--render-texture"],
        vec!["--render-texture", ""],
        vec!["--render-texture="],
        vec!["--render-texture=map", "--render-texture", "other"],
        vec!["--render-texture", "--other"],
        vec!["--render-texture", "map", "--render-texture", "other"],
        vec!["map.png", "other.png"],
        vec!["--other", "map"],
    ] {
        assert!(rpc_command("capture", &args).is_err(), "{args:?}");
    }
}

#[test]
fn graphics_commands_use_the_graphics_rpc_methods() {
    assert_eq!(
        rpc_request("graphics", None).ok(),
        Some(("render.graphics", json!({})))
    );
    assert_eq!(
        rpc_request("set-graphics", Some(r#"{"fxaa":true,"msaa":1}"#)).ok(),
        Some(("render.set_graphics", json!({"fxaa": true, "msaa": 1})))
    );
    assert!(rpc_request("graphics", Some("extra")).is_err());
    assert!(rpc_request("set-graphics", Some("[]")).is_err());
    assert!(rpc_request("set-graphics", None).is_err());
}

#[test]
fn the_display_commands_change_the_display_settings() {
    assert_eq!(
        rpc_request("vsync", Some("off")).ok(),
        Some(("render.set_display", json!({ "vsync": false })))
    );
    assert_eq!(
        rpc_request("vsync", Some("on")).ok(),
        Some(("render.set_display", json!({ "vsync": true })))
    );
    assert_eq!(
        rpc_request("frame-limit", Some("120")).ok(),
        Some(("render.set_display", json!({ "frame_limit": 120 })))
    );
}

#[test]
fn the_fog_command_changes_the_fog_density() {
    assert_eq!(
        rpc_request("fog", Some("0.04")).ok(),
        Some(("render.environment", json!({ "fog_density": 0.04_f32 })))
    );
    assert!(rpc_request("fog", Some("thick")).is_err());
    assert!(rpc_request("fog", None).is_err());
}

#[test]
fn the_sky_command_sets_the_gradient_or_a_sky_material() {
    let sky = "assets/materials/space-sky.mat";
    for (args, params) in [
        (vec!["gradient"], json!({ "sky": "gradient" })),
        (vec![sky], json!({ "sky": { "material": sky } })),
        (
            vec![sky, "--params", r#"{"starDensity": 1.4}"#],
            json!({ "sky": { "material": sky, "params": { "starDensity": 1.4 } } }),
        ),
    ] {
        assert_eq!(
            rpc_command("sky", &args).ok(),
            Some(("render.environment", params)),
            "{args:?}"
        );
    }
    for args in [
        vec![],
        vec!["gradient", "--params", "{}"],
        vec![sky, "--params"],
        vec![sky, "--params", "[1]"],
        vec![sky, "--params", "{", "extra"],
        vec![sky, "--tint", "{}"],
    ] {
        assert!(rpc_command("sky", &args).is_err(), "{args:?}");
    }
    assert!(RPC_COMMANDS.contains(&"sky"));
}

#[test]
fn the_sky_light_command_sets_or_removes_the_sky_light_file() {
    let diffuse = "assets/sky/storm-diffuse.ktx2";
    let specular = "assets/sky/storm-specular.ktx2";
    for (args, params) in [
        (
            vec![diffuse, specular],
            json!({ "sky_light_file": { "diffuse": diffuse, "specular": specular } }),
        ),
        (vec!["none"], json!({ "sky_light_file": null })),
    ] {
        assert_eq!(
            rpc_command("sky-light", &args).ok(),
            Some(("render.environment", params)),
            "{args:?}"
        );
    }
    for args in [
        vec![],
        vec![diffuse],
        vec![diffuse, specular, "extra"],
        vec!["none", "extra"],
        vec![diffuse, "none"],
        vec!["--diffuse", specular],
        vec![diffuse, "--specular"],
    ] {
        assert!(rpc_command("sky-light", &args).is_err(), "{args:?}");
    }
    assert!(RPC_COMMANDS.contains(&"sky-light"));
}

#[test]
fn the_window_mode_command_changes_the_window_mode() {
    for mode in ["windowed", "borderless", "fullscreen"] {
        assert_eq!(
            rpc_request("window-mode", Some(mode)).ok(),
            Some(("render.set_display", json!({ "window_mode": mode })))
        );
    }
    assert!(rpc_request("window-mode", Some("maximized")).is_err());
    assert!(rpc_request("window-mode", None).is_err());
}

#[test]
fn a_display_command_without_a_correct_value_is_not_a_request() {
    assert!(rpc_request("vsync", Some("maybe")).is_err());
    assert!(rpc_request("vsync", None).is_err());
    assert!(rpc_request("frame-limit", Some("fast")).is_err());
}

#[test]
fn the_project_option_can_come_after_the_command() {
    let args = split_words(&["state", "--project", "game"]);
    let (project_dir, rest) = split_project(&args).unwrap();
    assert_eq!(project_dir, Path::new("game"));
    assert_eq!(rest, [Word::Value("state")]);
}

#[test]
fn the_project_option_needs_one_value() {
    assert!(split_project(&split_words(&["state", "--project"])).is_err());
    assert!(split_project(&split_words(&["state", "--project", "--loop"])).is_err());
    let twice = split_words(&["--project", "a", "state", "--project", "b"]);
    assert!(split_project(&twice).is_err());
}

/// The hint list must name only commands that the match arms dispatch.
#[test]
fn each_hint_command_dispatches() {
    for command in RPC_COMMANDS
        .iter()
        .filter(|&&command| command != "mcp-bridge")
    {
        assert!(
            !matches!(
                rpc_command(command, &[]),
                Err(RpcRequestError::UnknownCommand(_))
            ),
            "{command}"
        );
    }
}

#[test]
fn a_mistyped_particles_command_gets_a_hint() {
    for (typed, nearest) in [
        ("particle-set", "particles-set"),
        ("particles-stat", "particles-state"),
        ("particles-emiter", "particles-emitter"),
        ("efects", "effects"),
    ] {
        let error = rpc_command(typed, &[]).unwrap_err().to_string();
        assert!(
            error.contains(&format!("Did you mean \"{nearest}\"?")),
            "{typed}: {error}"
        );
    }
}

#[test]
fn the_mesh_material_command_sends_a_material_patch_to_scene_update() {
    let patch = r#"{"unlit": true, "normal_texture": null}"#;
    assert_eq!(
        rpc_command("mesh-material", &["42", patch]).ok(),
        Some((
            "scene.update",
            json!({ "id": 42, "material": { "unlit": true, "normal_texture": null } })
        ))
    );
    for args in [
        vec![],
        vec!["42"],
        vec!["box", "{}"],
        vec!["42", "[1]"],
        vec!["42", "{"],
        vec!["42", "{}", "extra"],
    ] {
        assert!(rpc_command("mesh-material", &args).is_err(), "{args:?}");
    }
    assert!(RPC_COMMANDS.contains(&"mesh-material"));
}

#[test]
fn the_export_prefab_command_sends_the_path_and_the_instance_to_prefab_export() {
    assert_eq!(
        rpc_command("export-prefab", &["prefabs/harrow.pfb", "40"]).ok(),
        Some((
            "prefab.export",
            json!({ "path": "prefabs/harrow.pfb", "id": 40 })
        ))
    );
    for args in [
        vec![],
        vec!["prefabs/harrow.pfb"],
        vec!["prefabs/harrow.pfb", "harrow"],
        vec!["prefabs/harrow.pfb", "40", "extra"],
    ] {
        assert!(rpc_command("export-prefab", &args).is_err(), "{args:?}");
    }
    assert!(RPC_COMMANDS.contains(&"export-prefab"));
}

#[test]
fn audio_commands_send_the_exact_rpc_fields() {
    for (command, args, method, params) in [
        ("audio-state", vec![], "audio.state", json!({})),
        (
            "audio-play",
            vec![
                "assets/sounds/theme.ogg",
                "--bus",
                "music",
                "--volume",
                "0.8",
                "--loop",
                "--fade-in",
                "2",
            ],
            "audio.play",
            json!({
                "path": "assets/sounds/theme.ogg", "bus": "music", "volume": 0.8,
                "loop": true, "fade_in_seconds": 2.0
            }),
        ),
        (
            "audio-play",
            vec!["assets/sounds/jump.wav"],
            "audio.play",
            json!({ "path": "assets/sounds/jump.wav" }),
        ),
        (
            "audio-stop",
            vec!["3", "--fade", "0.5"],
            "audio.stop",
            json!({ "id": 3, "fade_seconds": 0.5 }),
        ),
        ("audio-stop", vec!["3"], "audio.stop", json!({ "id": 3 })),
        (
            "audio-sound-volume",
            vec!["3", "0.25", "--seconds", "1"],
            "audio.set_sound_volume",
            json!({ "id": 3, "volume": 0.25, "seconds": 1.0 }),
        ),
        (
            "audio-volume",
            vec!["0.5"],
            "audio.set_volume",
            json!({ "volume": 0.5 }),
        ),
        (
            "audio-bus",
            vec!["music", "--volume", "0.5", "--seconds", "1"],
            "audio.set_bus",
            json!({ "bus": "music", "volume": 0.5, "seconds": 1.0 }),
        ),
        (
            "audio-bus",
            vec!["music", "--mute"],
            "audio.set_bus",
            json!({ "bus": "music", "muted": true }),
        ),
        (
            "audio-bus",
            vec!["music", "--unmute"],
            "audio.set_bus",
            json!({ "bus": "music", "muted": false }),
        ),
        (
            "audio-stop-bus",
            vec!["music", "--fade", "1"],
            "audio.stop_bus",
            json!({ "bus": "music", "fade_seconds": 1.0 }),
        ),
    ] {
        assert_eq!(
            rpc_command(command, &args).unwrap(),
            (method, params),
            "{command} {args:?}"
        );
    }
}

#[test]
fn a_mistyped_audio_command_gets_a_hint() {
    for (typed, nearest) in [
        ("audio-stat", "audio-state"),
        ("audio-buss", "audio-bus"),
        ("audio-stopbus", "audio-stop-bus"),
    ] {
        let error = rpc_command(typed, &[]).unwrap_err().to_string();
        assert!(
            error.contains(&format!("Did you mean \"{nearest}\"?")),
            "{typed}: {error}"
        );
    }
}
