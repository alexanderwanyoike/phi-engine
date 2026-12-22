use phi_asset::{AssetKind, AssetPath, AssetServer};
use phi_audio::{
    apply_audio_command, AudioCommand, AudioError, BusName, FadeSeconds, PlaySoundArgs, SetBusArgs,
    Sound, SoundIds, Volume,
};
use phi_core::World;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::audio_state::AudioState;
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct PlayParams {
    path: String,
    bus: Option<String>,
    #[serde(default = "full_volume")]
    volume: f32,
    #[serde(default, rename = "loop")]
    looped: bool,
    #[serde(default)]
    fade_in_seconds: f32,
}

#[derive(Deserialize)]
struct SetBusParams {
    bus: String,
    volume: Option<f32>,
    muted: Option<bool>,
    #[serde(default)]
    seconds: f32,
}

fn full_volume() -> f32 {
    Volume::FULL.get()
}

pub(crate) fn state(world: &World) -> Result<Value, RpcErrorObject> {
    serde_json::to_value(AudioState::read(world)).map_err(RpcErrorObject::server_error)
}

/// Gives the ID of the new sound. The call waits for the file on the desktop, so the next frame
/// plays it.
pub(crate) fn play(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: PlayParams = parse(params)?;
    let path = sound_path(&params.path)?;
    let bus = params.bus.as_deref().map(bus_name).transpose()?;
    let volume = Volume::new(params.volume).map_err(RpcErrorObject::invalid_params)?;
    let fade_in =
        FadeSeconds::new(params.fade_in_seconds).map_err(RpcErrorObject::invalid_params)?;
    #[cfg(not(target_arch = "wasm32"))]
    wait_for_sound(world, &path).map_err(RpcErrorObject::server_error)?;
    let sound = world
        .resource_or_default::<AssetServer>()
        .load::<Sound>(&path.to_string())
        .map_err(RpcErrorObject::invalid_params)?;
    let id = world
        .resource_or_default::<SoundIds>()
        .allocate()
        .ok_or_else(|| RpcErrorObject::server_error("there are no free sound IDs"))?;
    let args = PlaySoundArgs {
        id,
        sound,
        bus,
        volume,
        looped: params.looped,
        fade_in,
    };
    command(world, AudioCommand::Play(args))?;
    Ok(json!({ "id": id.get() }))
}

pub(crate) fn set_bus(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: SetBusParams = parse(params)?;
    let args = SetBusArgs {
        bus: bus_name(&params.bus)?,
        volume: params
            .volume
            .map(Volume::new)
            .transpose()
            .map_err(RpcErrorObject::invalid_params)?,
        muted: params.muted,
        seconds: FadeSeconds::new(params.seconds).map_err(RpcErrorObject::invalid_params)?,
    };
    command(world, AudioCommand::SetBus(args))?;
    state(world)
}

fn parse<T: for<'de> Deserialize<'de>>(params: Value) -> Result<T, RpcErrorObject> {
    serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)
}

/// The same rule as a script sound: a WAV or Ogg file in `assets/`, with no label.
fn sound_path(path: &str) -> Result<AssetPath, RpcErrorObject> {
    let asset = AssetPath::new(path).map_err(RpcErrorObject::invalid_params)?;
    if asset.kind().ok() != Some(AssetKind::Sound) || asset.label().is_some() {
        return Err(RpcErrorObject::invalid_params(format!(
            "{path}: use a WAV or Ogg file path in assets/"
        )));
    }
    Ok(asset)
}

fn bus_name(bus: &str) -> Result<BusName, RpcErrorObject> {
    BusName::new(bus).map_err(RpcErrorObject::invalid_params)
}

/// A file that never loaded gives its load error.
#[cfg(not(target_arch = "wasm32"))]
fn wait_for_sound(world: &mut World, path: &AssetPath) -> Result<(), String> {
    use phi_asset::LoadState;
    match crate::scene_assets::wait_for_asset(world, path)? {
        Some(LoadState::Failed(error)) => Err(error.to_string()),
        _ => Ok(()),
    }
}

fn command(world: &mut World, command: AudioCommand) -> Result<(), RpcErrorObject> {
    apply_audio_command(world, command).map_err(|error| match error {
        // The bus is a name in the params, as an unknown emitter is for particles.
        AudioError::UnknownBus { .. } => RpcErrorObject::invalid_params(error),
    })
}
