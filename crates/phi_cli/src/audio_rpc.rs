use phi_engine::audio::{BusName, FadeSeconds, SoundPath, Volume};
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
            let params = with_time(
                json!({ "id": sound_id(id)? }),
                options,
                "--fade",
                "fade_seconds",
            )?;
            Ok(("audio.stop", params))
        }
        ("audio-sound-volume", [Word::Value(id), Word::Value(value), options @ ..]) => {
            let params = json!({ "id": sound_id(id)?, "volume": volume(Some(value))? });
            let params = with_time(params, options, "--seconds", "seconds")?;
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
            check_bus_change(&params)?;
            Ok(("audio.set_bus", params))
        }
        ("audio-stop-bus", [Word::Value(name), options @ ..]) => {
            let params = with_time(
                json!({ "bus": bus(Some(name))? }),
                options,
                "--fade",
                "fade_seconds",
            )?;
            Ok(("audio.stop_bus", params))
        }
        _ => Err(InvalidArguments),
    }
}

/// The rule of `audio.set_bus`: a change of the volume or the mute, and a fade time only with a
/// volume.
fn check_bus_change(params: &Value) -> Result<(), RpcRequestError> {
    let fades = params
        .get("seconds")
        .is_some_and(|seconds| seconds != &json!(0.0));
    let changes = params.get("muted").is_some() && !fades;
    if params.get("volume").is_some() || changes {
        Ok(())
    } else {
        Err(RpcRequestError::InvalidArguments)
    }
}

fn with_time(
    mut params: Value,
    options: &[Word],
    flag: &str,
    field: &str,
) -> Result<Value, RpcRequestError> {
    let mut options = Words::new(options);
    while let Some(option) = options.next() {
        if option != Word::Flag(flag) {
            return Err(RpcRequestError::InvalidArguments);
        }
        set_once(&mut params, field, seconds(options.value())?)?;
    }
    Ok(params)
}

fn sound_path(path: &str) -> Result<Value, RpcRequestError> {
    SoundPath::new(path).map_err(|_| RpcRequestError::InvalidArguments)?;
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

#[cfg(test)]
mod tests;
