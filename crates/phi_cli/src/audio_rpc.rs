use phi_engine::asset::{AssetKind, AssetPath};
use phi_engine::audio::{BusName, FadeSeconds, Volume};
use serde_json::{json, Value};

use crate::flags::{Word, Words};
use crate::rpc_params::set_once;
use crate::rpc_request_error::RpcRequestError;

/// The commands of the audio tools, with the checks of the RPC methods before a connection.
pub(crate) fn request(
    command: &str,
    args: &[Word],
) -> Result<(&'static str, Value), RpcRequestError> {
    use RpcRequestError::InvalidArguments;
    match (command, args) {
        ("audio-state", []) => Ok(("audio.state", json!({}))),
        ("audio-play", [Word::Value(path), options @ ..]) => {
            let mut params = json!({ "path": sound_path(path)? });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--bus") => ("bus", bus(options.value())?),
                    Word::Flag("--volume") => ("volume", volume(options.value())?),
                    Word::Flag("--loop") => ("loop", json!(true)),
                    Word::Flag("--fade-in") => ("fade_in_seconds", seconds(options.value())?),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("audio.play", params))
        }
        ("audio-stop", [Word::Value(id), options @ ..]) => {
            let params = with_fade(json!({ "id": sound_id(id)? }), options)?;
            Ok(("audio.stop", params))
        }
        ("audio-sound-volume", [Word::Value(id), Word::Value(value), options @ ..]) => {
            let mut params = json!({ "id": sound_id(id)?, "volume": volume(Some(value))? });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let Word::Flag("--seconds") = option else {
                    return Err(InvalidArguments);
                };
                set_once(&mut params, "seconds", seconds(options.value())?)?;
            }
            Ok(("audio.set_sound_volume", params))
        }
        ("audio-volume", [Word::Value(value)]) => Ok((
            "audio.set_volume",
            json!({ "volume": volume(Some(value))? }),
        )),
        ("audio-bus", [Word::Value(name), options @ ..]) => {
            let mut params = json!({ "bus": bus(Some(name))? });
            let mut options = Words::new(options);
            while let Some(option) = options.next() {
                let (field, value) = match option {
                    Word::Flag("--volume") => ("volume", volume(options.value())?),
                    Word::Flag("--mute") => ("muted", json!(true)),
                    Word::Flag("--unmute") => ("muted", json!(false)),
                    Word::Flag("--seconds") => ("seconds", seconds(options.value())?),
                    _ => return Err(InvalidArguments),
                };
                set_once(&mut params, field, value)?;
            }
            Ok(("audio.set_bus", params))
        }
        ("audio-stop-bus", [Word::Value(name), options @ ..]) => {
            let params = with_fade(json!({ "bus": bus(Some(name))? }), options)?;
            Ok(("audio.stop_bus", params))
        }
        _ => Err(InvalidArguments),
    }
}

/// Reads the one option `--fade <s>` of a stop.
fn with_fade(mut params: Value, options: &[Word]) -> Result<Value, RpcRequestError> {
    let mut options = Words::new(options);
    while let Some(option) = options.next() {
        let Word::Flag("--fade") = option else {
            return Err(RpcRequestError::InvalidArguments);
        };
        set_once(&mut params, "fade_seconds", seconds(options.value())?)?;
    }
    Ok(params)
}

fn sound_path(path: &str) -> Result<Value, RpcRequestError> {
    let asset = AssetPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
    if asset.kind().ok() != Some(AssetKind::Sound) || asset.label().is_some() {
        return Err(RpcRequestError::InvalidArguments);
    }
    Ok(json!(path))
}

fn bus(name: Option<&str>) -> Result<Value, RpcRequestError> {
    let name = name.ok_or(RpcRequestError::InvalidArguments)?;
    BusName::new(name).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(name))
}

fn sound_id(id: &str) -> Result<u64, RpcRequestError> {
    id.parse().map_err(|_| RpcRequestError::InvalidArguments)
}

// The check is on an f32, as the RPC reads it, and the JSON keeps the typed digits, so 0.8 stays 0.8.
fn volume(value: Option<&str>) -> Result<Value, RpcRequestError> {
    let value = number(value)?;
    Volume::new(value as f32).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(value))
}

fn seconds(value: Option<&str>) -> Result<Value, RpcRequestError> {
    let value = number(value)?;
    FadeSeconds::new(value as f32).map_err(|_| RpcRequestError::InvalidArguments)?;
    Ok(json!(value))
}

fn number(value: Option<&str>) -> Result<f64, RpcRequestError> {
    value
        .ok_or(RpcRequestError::InvalidArguments)?
        .parse()
        .map_err(|_| RpcRequestError::InvalidArguments)
}
