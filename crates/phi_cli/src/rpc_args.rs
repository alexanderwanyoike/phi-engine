use std::path::Path;
use std::slice;

use phi_engine::render::RenderPreference;
use serde_json::json;

use crate::flags::{Flags, Word};
use crate::{
    animation_rpc, audio_rpc, capture_rpc, display_rpc, particle_rpc, physics_rpc,
    rpc_params::on_off, rpc_request_error::RpcRequestError, saves_rpc, settings_rpc, vibration_rpc,
};

/// Separates `--project <dir>` from the other words of `phi rpc`.
pub(crate) fn split_project<'a>(args: &[Word<'a>]) -> Result<(&'a Path, Vec<Word<'a>>), String> {
    let mut rest = args.to_vec();
    let Some(index) = rest
        .iter()
        .position(|&word| word == Word::Flag("--project"))
    else {
        return Ok((Path::new("."), rest));
    };
    let Some(&(Word::Value(dir) | Word::Attached(dir))) =
        rest.get(index + 1).filter(|word| !word.text().is_empty())
    else {
        return Err("--project needs a folder".to_string());
    };
    rest.drain(index..=index + 1);
    if rest.contains(&Word::Flag("--project")) {
        return Err("give --project only one time".to_string());
    }
    Ok((Path::new(dir), rest))
}

/// The flag that comes before the command of `phi rpc`.
const PROJECT_FLAGS: Flags = Flags {
    values: &["--project"],
    switches: &[],
};

/// Refuses a flag that the command of `phi rpc`, the first word, does not know, with the nearest
/// flag. The command parsers below match their flags by name and would give no hint.
pub(crate) fn check_rpc_flags(words: &[Word]) -> Result<(), String> {
    let Some((command, args)) = words.split_first() else {
        return Ok(());
    };
    // split_project has taken `--project` out, so a flag in place of the command is unknown.
    PROJECT_FLAGS.check("rpc", slice::from_ref(command))?;
    let command = command.text();
    // An unknown command has no flags to check. Its own error names the nearest command.
    if !RPC_COMMANDS.contains(&command) {
        return Ok(());
    }
    rpc_flags(command).check(&format!("rpc {command}"), args)
}

fn rpc_flags(cmd: &str) -> Flags {
    match cmd {
        "sky" => Flags {
            values: &["--params"],
            switches: &[],
        },
        "capture" => Flags {
            values: &["--render-texture"],
            switches: &[],
        },
        "window-mode" | "display-mode" | "window-size" | "monitor" => Flags {
            values: &[],
            switches: &[display_rpc::KEEP],
        },
        "play-clip" => Flags {
            values: &["--from", "--time", "--speed", "--crossfade", "--layer"],
            switches: &["--loop"],
        },
        "set-layer" => Flags {
            values: &["--bones", "--weight"],
            switches: &[],
        },
        "stop-layer" => Flags {
            values: &["--crossfade"],
            switches: &[],
        },
        "set-markers" => Flags {
            values: &["--from"],
            switches: &[],
        },
        "particles-set" => Flags {
            values: &["--effect", "--tint", "--seed"],
            switches: &["--play", "--stop", "--despawn-when-done", "--reset"],
        },
        "particles-emitter" => Flags {
            values: &["--set"],
            switches: &["--reset"],
        },
        "ray-cast" => Flags {
            values: &[
                "--from",
                "--direction",
                "--max-distance",
                "--mask",
                "--exclude",
            ],
            switches: &["--include-sensors"],
        },
        "shape-cast" => Flags {
            values: &[
                "--shape",
                "--from",
                "--direction",
                "--max-distance",
                "--mask",
                "--exclude",
            ],
            switches: &["--include-sensors"],
        },
        "overlap" => Flags {
            values: &["--shape", "--position", "--mask", "--exclude"],
            switches: &["--include-sensors"],
        },
        "apply-impulse" => Flags {
            values: &["--impulse", "--at"],
            switches: &[],
        },
        "set-physics" => Flags {
            values: &[
                "--gravity",
                "--gravity-2d",
                "--interpolation",
                "--debug-view",
            ],
            switches: &[],
        },
        "audio-play" => Flags {
            values: &["--bus", "--volume", "--fade-in"],
            switches: &["--loop"],
        },
        "audio-stop" | "audio-stop-bus" => Flags {
            values: &["--fade"],
            switches: &[],
        },
        "audio-sound-volume" => Flags {
            values: &["--seconds"],
            switches: &[],
        },
        "audio-bus" => Flags {
            values: &["--volume", "--seconds"],
            switches: &["--mute", "--unmute"],
        },
        "saves-read" | "saves-delete" => Flags {
            values: &["--slot"],
            switches: &[],
        },
        "saves-write" => Flags {
            values: &["--version", "--data", "--slot"],
            switches: &[],
        },
        "settings-set" => Flags {
            values: &["--text-scale", "--vibration"],
            switches: &[],
        },
        "vibrate" => Flags {
            values: &["--strength", "--low", "--high", "--seconds"],
            switches: &[],
        },
        _ => Flags::NONE,
    }
}

/// Returns the RPC method and parameters for a `phi rpc` command.
fn rpc_request(
    cmd: &str,
    arg: Option<&str>,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let number = |default: f32| arg.and_then(|s| s.parse::<f32>().ok()).unwrap_or(default);
    use RpcRequestError::InvalidArguments;
    Ok(match cmd {
        "state" => ("engine.state", json!({})),
        "list" => ("scene.list", json!({})),
        "export" => ("scene.export", json!({})),
        "bloom" => (
            "render.post_process",
            json!({ "bloom_intensity": number(0.55) }),
        ),
        "saturation" => ("render.post_process", json!({ "saturation": number(1.25) })),
        "fog" => {
            let density: f32 = arg
                .ok_or(InvalidArguments)?
                .parse()
                .map_err(|_| InvalidArguments)?;
            ("render.environment", json!({ "fog_density": density }))
        }
        "sky-turn" => {
            let word = arg.ok_or(InvalidArguments)?;
            let turn = word
                .parse::<f32>()
                .ok()
                .filter(|turn| turn.is_finite())
                .ok_or_else(|| RpcRequestError::InvalidSkyTurn(word.to_owned()))?;
            ("render.environment", json!({ "sky_turn": turn }))
        }
        "vsync" => {
            let vsync = on_off(arg.ok_or(InvalidArguments)?)?;
            ("render.set_display", json!({ "vsync": vsync }))
        }
        "render-stats" if arg.is_none() => ("render.stats", json!({})),
        "render-textures" if arg.is_none() => ("render.textures", json!({})),
        "graphics" if arg.is_none() => ("render.graphics", json!({})),
        "fonts" if arg.is_none() => ("ui.fonts", json!({})),
        "set-graphics" => {
            let patch: serde_json::Value =
                phi_json::parse(arg.ok_or(RpcRequestError::MissingGraphics)?.as_bytes())?;
            if !patch.is_object() {
                return Err(RpcRequestError::GraphicsObject);
            }
            ("render.set_graphics", patch)
        }
        "render-level" => (
            "render.level",
            match arg {
                Some(value) => {
                    json!({ "level": value.parse::<RenderPreference>().map_err(|_| InvalidArguments)? })
                }
                None => json!({}),
            },
        ),
        "frame-limit" => {
            let limit: u32 = arg
                .ok_or(InvalidArguments)?
                .parse()
                .map_err(|_| InvalidArguments)?;
            ("render.set_display", json!({ "frame_limit": limit }))
        }
        "step" => {
            let count: u32 = arg.and_then(|s| s.parse().ok()).unwrap_or(1);
            ("playtest.step", json!({ "count": count }))
        }
        _ if RPC_COMMANDS.contains(&cmd) => return Err(InvalidArguments),
        _ => return Err(RpcRequestError::UnknownCommand(cmd.to_owned())),
    })
}

/// The commands of `phi rpc`, for the hint of an unknown command. The match arms dispatch first,
/// so a command that is not on this list still works.
pub(crate) const RPC_COMMANDS: &[&str] = &[
    "state",
    "list",
    "export",
    "export-prefab",
    "bloom",
    "saturation",
    "fog",
    "sky-turn",
    "sky",
    "sky-light",
    "mesh-material",
    "vsync",
    "display",
    "window-mode",
    "display-mode",
    "window-size",
    "monitor",
    "confirm-display",
    "revert-display",
    "render-stats",
    "render-textures",
    "graphics",
    "set-graphics",
    "render-level",
    "frame-limit",
    "step",
    "play-clip",
    "clip-state",
    "set-layer",
    "stop-layer",
    "markers",
    "set-markers",
    "particles-set",
    "particles-clear",
    "particles-emitter",
    "particles-burst",
    "particles-state",
    "effects",
    "ray-cast",
    "shape-cast",
    "overlap",
    "set-body",
    "set-collider",
    "set-character-body",
    "set-joint",
    "apply-impulse",
    "physics",
    "set-physics",
    "audio-state",
    "audio-play",
    "audio-stop",
    "audio-sound-volume",
    "audio-volume",
    "audio-bus",
    "audio-stop-bus",
    "saves-list",
    "saves-read",
    "saves-write",
    "saves-delete",
    "settings-state",
    "settings-set",
    "settings-save",
    "settings-reset",
    "vibration",
    "vibrate",
    "stop-vibration",
    "fonts",
    "capture",
    "mcp-bridge",
];

pub(crate) fn rpc_command(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    match command {
        "play-clip" | "clip-state" | "set-layer" | "stop-layer" | "markers" | "set-markers" => {
            animation_rpc::request(command, args)
        }
        "particles-set" | "particles-clear" | "particles-emitter" | "particles-burst"
        | "particles-state" | "effects" => particle_rpc::request(command, args),
        "ray-cast" | "shape-cast" | "overlap" | "set-body" | "set-collider"
        | "set-character-body" | "set-joint" | "apply-impulse" | "physics" | "set-physics" => {
            physics_rpc::request(command, args)
        }
        "audio-state" | "audio-play" | "audio-stop" | "audio-sound-volume" | "audio-volume"
        | "audio-bus" | "audio-stop-bus" => audio_rpc::request(command, args),
        "saves-list" | "saves-read" | "saves-write" | "saves-delete" => {
            saves_rpc::request(command, args)
        }
        "settings-state" | "settings-set" | "settings-save" | "settings-reset" => {
            settings_rpc::request(command, args)
        }
        "vibration" | "vibrate" | "stop-vibration" => vibration_rpc::request(command, args),
        "display" | "window-mode" | "display-mode" | "window-size" | "monitor"
        | "confirm-display" | "revert-display" => display_rpc::request(command, args),
        "capture" => capture_rpc::request(args),
        "sky" => sky_request(args),
        "sky-light" => sky_light_request(args),
        "mesh-material" => mesh_material_request(args),
        "export-prefab" => export_prefab_request(args),
        _ => rpc_request(command, args.first().copied().map(Word::text)),
    }
}

/// `phi rpc sky gradient` or `phi rpc sky <path.mat> [--params '<json>']`.
fn sky_request(args: &[Word]) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let sky = match args {
        [Word::Value("gradient")] => json!("gradient"),
        [Word::Value(material)] => json!({ "material": material }),
        [Word::Value(material), Word::Flag("--params"), Word::Value(params) | Word::Attached(params)]
            if *material != "gradient" =>
        {
            let params: serde_json::Map<String, serde_json::Value> =
                phi_json::parse(params.as_bytes()).map_err(RpcRequestError::ArgumentJson)?;
            json!({ "material": material, "params": params })
        }
        _ => return Err(InvalidArguments),
    };
    Ok(("render.environment", json!({ "sky": sky })))
}

/// `phi rpc sky-light <diffuse.ktx2> <specular.ktx2>` or `phi rpc sky-light none`.
fn sky_light_request(args: &[Word]) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let file = match args {
        [Word::Value("none")] => json!(null),
        [Word::Value(diffuse), Word::Value(specular)]
            if *diffuse != "none" && *specular != "none" =>
        {
            json!({ "diffuse": diffuse, "specular": specular })
        }
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok(("render.environment", json!({ "sky_light_file": file })))
}

/// `phi rpc mesh-material <id> '<json>'`.
fn mesh_material_request(
    args: &[Word],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let [Word::Value(id), Word::Value(patch)] = args else {
        return Err(InvalidArguments);
    };
    let id: u64 = id.parse().map_err(|_| InvalidArguments)?;
    let patch: serde_json::Map<String, serde_json::Value> =
        phi_json::parse(patch.as_bytes()).map_err(RpcRequestError::ArgumentJson)?;
    Ok(("scene.update", json!({ "id": id, "material": patch })))
}

/// `phi rpc export-prefab <path> <id>`.
fn export_prefab_request(
    args: &[Word],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let [Word::Value(path), Word::Value(id)] = args else {
        return Err(InvalidArguments);
    };
    let id: u64 = id.parse().map_err(|_| InvalidArguments)?;
    Ok(("prefab.export", json!({ "path": path, "id": id })))
}

#[cfg(test)]
mod display_tests;
#[cfg(test)]
mod tests;
