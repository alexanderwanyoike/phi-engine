use std::num::NonZeroU32;

use phi_engine::render::RenderPreference;
use serde_json::json;

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::RpcLine;
use crate::{
    animation_rpc, audio_rpc, capture_rpc, cloth_rpc, display_rpc, particle_rpc, physics_rpc,
    ragdoll_rpc,
    rpc_params::{entity_id, on_off, true_false},
    rpc_request_error::RpcRequestError,
    saves_rpc, settings_rpc, vibration_rpc,
};

/// Returns the RPC method and parameters for a `phi rpc` command.
fn rpc_request(
    cmd: &str,
    args: &[&str],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    let arg = match *args {
        [] => None,
        [arg] => Some(arg),
        _ => return Err(InvalidArguments),
    };
    Ok(match cmd {
        "state" if arg.is_none() => ("engine.state", json!({})),
        "list" if arg.is_none() => ("scene.list", json!({})),
        "tree" if arg.is_none() => ("scene.tree", json!({})),
        "export" if arg.is_none() => ("scene.export", json!({})),
        "bloom" => {
            let bloom = number(cmd, "a finite number, such as 0.5", arg)?;
            ("render.post_process", json!({ "bloom_intensity": bloom }))
        }
        "saturation" => {
            let saturation = number(cmd, "a finite number, such as 1.2", arg)?;
            ("render.post_process", json!({ "saturation": saturation }))
        }
        "fog" => {
            let density = number(cmd, "a finite number, such as 0.04", arg)?;
            ("render.environment", json!({ "fog_density": density }))
        }
        "sky-turn" => {
            let turn = number(cmd, "a finite number of radians, such as 1.5", arg)?;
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
            let needs = "a whole number of steps, such as 6";
            let count: NonZeroU32 = arg
                .unwrap_or("1")
                .parse()
                .map_err(|_| wrong_number(cmd, needs, arg))?;
            ("playtest.step", json!({ "count": count }))
        }
        _ => return Err(InvalidArguments),
    })
}

/// The number after `command`. An `f32` reads NaN and infinity, but JSON has no form for them.
fn number(command: &str, needs: &'static str, arg: Option<&str>) -> Result<f32, RpcRequestError> {
    arg.and_then(|text| text.parse().ok())
        .filter(|number: &f32| number.is_finite())
        .ok_or_else(|| wrong_number(command, needs, arg))
}

fn wrong_number(command: &str, needs: &'static str, arg: Option<&str>) -> RpcRequestError {
    RpcRequestError::WrongNumber {
        command: command.to_owned(),
        needs,
        value: arg.unwrap_or("no number").to_owned(),
    }
}

/// All commands of `phi rpc`. A command that is not on this list is unknown, also when a match arm
/// below has it. The hint of an unknown command names one of these.
pub(crate) const RPC_COMMANDS: &[&str] = &[
    "state",
    "list",
    "tree",
    "set-parent",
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
    "ragdoll",
    "start-ragdoll",
    "stop-ragdoll",
    "set-rig",
    "cloth",
    "set-cloth",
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

/// The RPC method and the parameters of a `phi rpc` command.
pub(crate) fn rpc_command(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    // This check comes before the flags, because phi does not know the flags of such a command.
    if !RPC_COMMANDS.contains(&command) {
        return Err(RpcRequestError::UnknownCommand(command.to_owned()));
    }
    match command {
        "ray-cast" | "shape-cast" | "overlap" | "set-body" | "set-collider"
        | "set-character-body" | "set-joint" | "apply-impulse" | "physics" | "set-physics" => {
            physics_rpc::request(command, line)
        }
        "ragdoll" | "start-ragdoll" | "stop-ragdoll" | "set-rig" => {
            ragdoll_rpc::request(command, line)
        }
        "cloth" | "set-cloth" => cloth_rpc::request(command, line),
        "play-clip" | "clip-state" | "set-layer" | "stop-layer" | "markers" | "set-markers" => {
            animation_rpc::request(command, line)
        }
        "audio-state" | "audio-play" | "audio-stop" | "audio-sound-volume" | "audio-volume"
        | "audio-bus" | "audio-stop-bus" => audio_rpc::request(command, line),
        "particles-set" | "particles-clear" | "particles-emitter" | "particles-burst"
        | "particles-state" | "effects" => particle_rpc::request(command, line),
        "saves-list" | "saves-read" | "saves-write" | "saves-delete" => {
            saves_rpc::request(command, line)
        }
        "settings-state" | "settings-set" | "settings-save" | "settings-reset" => {
            settings_rpc::request(command, line)
        }
        "vibration" | "vibrate" | "stop-vibration" => vibration_rpc::request(command, line),
        "display" | "window-mode" | "display-mode" | "window-size" | "monitor"
        | "confirm-display" | "revert-display" => display_rpc::request(command, line),
        "capture" => capture_rpc::request(command, line),
        "sky" => sky_request(line),
        "sky-light" => sky_light_request(line),
        "mesh-material" => mesh_material_request(line),
        "set-parent" => set_parent_request(line),
        "export-prefab" => export_prefab_request(line),
        _ => rpc_request(command, &line.read(command, &[])?.values()),
    }
}

const SKY_PARAMS: RpcFlag = RpcFlag::value("--params", "params", json_map);

/// `phi rpc sky gradient` or `phi rpc sky <path.mat> [--params '<json>']`.
fn sky_request(line: &mut RpcLine) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let args = line.read("sky", &[SKY_PARAMS])?;
    let material = match args.values()[..] {
        ["gradient"] if !args.has_fields() => None,
        [material] if material != "gradient" => Some(json!({ "material": material })),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    let sky = material.map_or(json!("gradient"), |material| args.params(material));
    Ok(("render.environment", json!({ "sky": sky })))
}

/// `phi rpc sky-light <diffuse.ktx2> <specular.ktx2>` or `phi rpc sky-light none`.
fn sky_light_request(
    line: &mut RpcLine,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let file = match line.read("sky-light", &[])?.values()[..] {
        ["none"] => json!(null),
        [diffuse, specular] if diffuse != "none" && specular != "none" => {
            json!({ "diffuse": diffuse, "specular": specular })
        }
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok(("render.environment", json!({ "sky_light_file": file })))
}

/// `phi rpc mesh-material <id> '<json>'`.
fn mesh_material_request(
    line: &mut RpcLine,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let args = line.read("mesh-material", &[])?;
    let [id, patch] = args.values()[..] else {
        return Err(RpcRequestError::InvalidArguments);
    };
    Ok((
        "scene.update",
        json!({ "id": entity_id(id)?, "material": json_map(patch)? }),
    ))
}

const KEEP_WORLD: RpcFlag = RpcFlag::value("--keep-world", "keep_world", true_false);

/// `phi rpc set-parent <id> <parent-id or none> [--keep-world <true|false>]`.
fn set_parent_request(
    line: &mut RpcLine,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let args = line.read("set-parent", &[KEEP_WORLD])?;
    let (id, parent) = match args.values()[..] {
        [id, "none"] => (id, None),
        [id, parent] => (id, Some(entity_id(parent)?)),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    let fields = json!({ "id": entity_id(id)?, "parent": parent });
    Ok(("scene.set_parent", args.params(fields)))
}

/// `phi rpc export-prefab <path> <id>`.
fn export_prefab_request(
    line: &mut RpcLine,
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let args = line.read("export-prefab", &[])?;
    let [path, id] = args.values()[..] else {
        return Err(RpcRequestError::InvalidArguments);
    };
    Ok((
        "prefab.export",
        json!({ "path": path, "id": entity_id(id)? }),
    ))
}

/// A JSON object. The error of another JSON value names its type.
fn json_map(text: &str) -> Result<serde_json::Value, RpcRequestError> {
    phi_json::parse::<serde_json::Map<String, serde_json::Value>>(text.as_bytes())
        .map(Into::into)
        .map_err(RpcRequestError::ArgumentJson)
}

/// The RPC method and the parameters of the line `phi rpc <words>`.
#[cfg(test)]
pub(crate) fn request_of(
    words: &[&str],
) -> Result<(&'static str, serde_json::Value), RpcRequestError> {
    let mut line = RpcLine::new(crate::arguments::parser_of(words));
    let command = line.command()?.expect("a command");
    rpc_command(&command, &mut line)
}

#[cfg(test)]
mod display_tests;
#[cfg(test)]
mod tests;
