use phi_engine::audio::{BusName, FadeSeconds, SoundPath, Volume};
use serde_json::{json, Value};

use crate::rpc_flag::RpcFlag;
use crate::rpc_line::{RpcArguments, RpcLine};
use crate::rpc_request_error::RpcRequestError;

const VOLUME: RpcFlag = RpcFlag::value("--volume", "volume", volume);
const MUTE: RpcFlag = RpcFlag::switch("--mute", "muted", true);
const UNMUTE: RpcFlag = RpcFlag::switch("--unmute", "muted", false);
const SECONDS: RpcFlag = RpcFlag::value("--seconds", "seconds", seconds);
const FADE: RpcFlag = RpcFlag::value("--fade", "fade_seconds", seconds);

const PLAY_FLAGS: &[RpcFlag] = &[
    RpcFlag::value("--bus", "bus", bus),
    VOLUME,
    RpcFlag::value("--fade-in", "fade_in_seconds", seconds),
    RpcFlag::switch("--loop", "loop", true),
];

/// The commands of the audio tools, with the checks of the RPC methods before a connection.
pub(crate) fn request(
    command: &str,
    line: &mut RpcLine,
) -> Result<(&'static str, Value), RpcRequestError> {
    let flags = match command {
        "audio-play" => PLAY_FLAGS,
        "audio-stop" | "audio-stop-bus" => &[FADE],
        "audio-sound-volume" => &[SECONDS],
        "audio-bus" => &[VOLUME, SECONDS, MUTE, UNMUTE],
        _ => &[],
    };
    let args = line.read(command, flags)?;
    let (method, fields) = match (command, args.values().as_slice()) {
        ("audio-state", []) => ("audio.state", json!({})),
        ("audio-play", [path]) => ("audio.play", json!({ "path": sound_path(path)? })),
        ("audio-stop", [id]) => ("audio.stop", json!({ "id": sound_id(id)? })),
        ("audio-sound-volume", [id, value]) => (
            "audio.set_sound_volume",
            json!({ "id": sound_id(id)?, "volume": volume(value)? }),
        ),
        ("audio-volume", [value]) => ("audio.set_volume", json!({ "volume": volume(value)? })),
        ("audio-bus", [name]) if is_bus_change(&args) => {
            ("audio.set_bus", json!({ "bus": bus(name)? }))
        }
        ("audio-stop-bus", [name]) => ("audio.stop_bus", json!({ "bus": bus(name)? })),
        _ => return Err(RpcRequestError::InvalidArguments),
    };
    Ok((method, args.params(fields)))
}

/// The rule of `audio.set_bus`: a change of the volume or the mute, and a fade time only with a
/// volume.
fn is_bus_change(args: &RpcArguments) -> bool {
    let fades = args
        .field(SECONDS)
        .is_some_and(|seconds| seconds != &json!(0.0));
    args.field(VOLUME).is_some() || (args.field(MUTE).is_some() && !fades)
}

fn sound_path(path: &str) -> Result<Value, RpcRequestError> {
    SoundPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(path))
}

fn bus(name: &str) -> Result<Value, RpcRequestError> {
    BusName::new(name).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(name))
}

fn sound_id(id: &str) -> Result<u64, RpcRequestError> {
    id.parse().map_err(|_| RpcRequestError::InvalidArguments)
}

// The check is on an f32, as the RPC reads it, and the JSON keeps the typed digits, so 0.8 stays 0.8.
fn volume(text: &str) -> Result<Value, RpcRequestError> {
    let value = number(text)?;
    Volume::new(value as f32).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(value))
}

fn seconds(text: &str) -> Result<Value, RpcRequestError> {
    let value = number(text)?;
    FadeSeconds::new(value as f32).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(value))
}

fn number(text: &str) -> Result<f64, RpcRequestError> {
    text.parse().map_err(|_| RpcRequestError::InvalidArguments)
}

#[cfg(test)]
mod tests;
