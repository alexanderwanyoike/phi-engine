use std::path::PathBuf;

use super::rpc_command as rpc_command_of_line;
use super::*;
use crate::arguments::parser_of;

/// The request of `phi rpc <command> <args>`.
fn rpc_command(
    command: &str,
    args: &[&str],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    request_of(&[&[command], args].concat())
}

#[test]
fn render_stats_command_uses_the_rpc_method() {
    assert_eq!(
        rpc_command("render-stats", &[]).ok(),
        Some(("render.stats", json!({})))
    );
    assert!(rpc_command("render-stats", &["extra"]).is_err());
}

#[test]
fn the_tree_command_uses_the_tree_method() {
    assert_eq!(
        rpc_command("tree", &[]).ok(),
        Some(("scene.tree", json!({})))
    );
    assert!(rpc_command("tree", &["8"]).is_err());
}

#[test]
fn the_set_parent_command_takes_an_entity_and_its_parent_or_none() {
    for (args, params) in [
        (vec!["8", "3"], json!({ "id": 8, "parent": 3 })),
        (vec!["8", "none"], json!({ "id": 8, "parent": null })),
        (
            vec!["8", "3", "--keep-world", "false"],
            json!({ "id": 8, "parent": 3, "keep_world": false }),
        ),
    ] {
        assert_eq!(
            rpc_command("set-parent", &args).ok(),
            Some(("scene.set_parent", params)),
            "{args:?}"
        );
    }
    for args in [
        vec!["8"],
        vec!["8", "root"],
        vec!["none", "3"],
        vec!["8", "3", "4"],
        vec!["8", "3", "--keep-world", "no"],
    ] {
        assert!(rpc_command("set-parent", &args).is_err(), "{args:?}");
    }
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
        rpc_command("graphics", &[]).ok(),
        Some(("render.graphics", json!({})))
    );
    assert_eq!(
        rpc_command("set-graphics", &[r#"{"fxaa":true,"msaa":1}"#]).ok(),
        Some(("render.set_graphics", json!({"fxaa": true, "msaa": 1})))
    );
    assert!(rpc_command("graphics", &["extra"]).is_err());
    assert!(rpc_command("set-graphics", &["[]"]).is_err());
    assert!(rpc_command("set-graphics", &[]).is_err());
}

#[test]
fn the_display_commands_change_the_display_settings() {
    assert_eq!(
        rpc_command("vsync", &["off"]).ok(),
        Some(("render.set_display", json!({ "vsync": false })))
    );
    assert_eq!(
        rpc_command("vsync", &["on"]).ok(),
        Some(("render.set_display", json!({ "vsync": true })))
    );
    assert_eq!(
        rpc_command("frame-limit", &["120"]).ok(),
        Some(("render.set_display", json!({ "frame_limit": 120 })))
    );
}

#[test]
fn the_fog_command_changes_the_fog_density() {
    assert_eq!(
        rpc_command("fog", &["0.04"]).ok(),
        Some(("render.environment", json!({ "fog_density": 0.04_f32 })))
    );
}

#[test]
fn the_sky_turn_command_turns_the_sky() {
    assert_eq!(
        rpc_command("sky-turn", &["1.5"]).ok(),
        Some(("render.environment", json!({ "sky_turn": 1.5_f32 })))
    );
    // An f32 reads NaN and inf, but JSON has no form for them.
    for word in ["NaN", "inf", "1e39", "east"] {
        let error = rpc_command("sky-turn", &[word]).unwrap_err().to_string();
        assert_eq!(
            error,
            format!("sky-turn needs a finite number of radians, such as 1.5. It got {word}.")
        );
    }
    assert!(rpc_command("sky-turn", &[]).is_err());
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
fn a_display_command_without_a_correct_value_is_not_a_request() {
    assert!(rpc_command("vsync", &["maybe"]).is_err());
    assert!(rpc_command("vsync", &[]).is_err());
    assert!(rpc_command("frame-limit", &["fast"]).is_err());
}

/// The project folder of the line `phi rpc <words>`.
fn project_of(words: &[&str]) -> Result<PathBuf, String> {
    let mut line = RpcLine::new(parser_of(words));
    let request = line
        .command()
        .and_then(|command| rpc_command_of_line(&command.expect("a command"), &mut line));
    request.map_err(|error| error.to_string())?;
    Ok(line.project().to_owned())
}

#[test]
fn the_project_option_can_come_after_the_command() {
    assert_eq!(project_of(&["state"]), Ok(PathBuf::from(".")));
    for words in [
        ["state", "--project", "game"],
        ["--project", "game", "state"],
    ] {
        assert_eq!(project_of(&words), Ok(PathBuf::from("game")), "{words:?}");
    }
}

#[test]
fn the_project_option_needs_one_value() {
    assert!(project_of(&["state", "--project"]).is_err());
    assert!(project_of(&["state", "--project", "--loop"]).is_err());
    assert!(project_of(&["--project", "a", "state", "--project", "b"]).is_err());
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

#[test]
fn a_number_that_is_wrong_or_not_there_is_not_the_default() {
    for (command, needs) in [
        ("bloom", "a finite number, such as 0.5"),
        ("saturation", "a finite number, such as 1.2"),
        ("fog", "a finite number, such as 0.04"),
    ] {
        for (args, got) in [
            (&["NaN"][..], "NaN"),
            (&["inf"], "inf"),
            (&["1e39"], "1e39"),
            (&["much"], "much"),
            (&[], "no number"),
        ] {
            assert_eq!(
                rpc_command(command, args).unwrap_err().to_string(),
                format!("{command} needs {needs}. It got {got}.")
            );
        }
    }
    for word in ["-1", "0", "2.5", "many"] {
        assert_eq!(
            rpc_command("step", &[word]).unwrap_err().to_string(),
            format!("step needs a whole number of steps, such as 6. It got {word}.")
        );
    }
}

#[test]
fn the_picture_and_step_commands_send_their_number() {
    for (command, args, request) in [
        (
            "bloom",
            &["0.5"][..],
            ("render.post_process", json!({ "bloom_intensity": 0.5 })),
        ),
        (
            "saturation",
            &["1.5"],
            ("render.post_process", json!({ "saturation": 1.5 })),
        ),
        ("step", &["6"], ("playtest.step", json!({ "count": 6 }))),
        ("step", &[], ("playtest.step", json!({ "count": 1 }))),
    ] {
        assert_eq!(rpc_command(command, args).unwrap(), request, "{command}");
    }
}
