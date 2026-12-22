use phi_asset::AssetServer;
use phi_audio::{
    apply_audio_command, is_sound_active, AudioCommand, AudioError, AudioMixer, BusName,
    FadeSeconds, PlaySoundArgs, SetBusArgs, Sound, SoundId, SoundIds, SoundPath, Volume,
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
struct StopParams {
    id: u64,
    #[serde(default)]
    fade_seconds: f32,
}

#[derive(Deserialize)]
struct SoundVolumeParams {
    id: u64,
    volume: f32,
    #[serde(default)]
    seconds: f32,
}

#[derive(Deserialize)]
struct VolumeParams {
    volume: f32,
}

#[derive(Deserialize)]
struct StopBusParams {
    bus: String,
    #[serde(default)]
    fade_seconds: f32,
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

/// The call waits for the file on the desktop, so the next frame plays it.
pub(crate) fn play(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: PlayParams = parse(params)?;
    let path = SoundPath::new(&params.path).map_err(RpcErrorObject::invalid_params)?;
    let bus = params.bus.as_deref().map(bus_name).transpose()?;
    let volume = volume(params.volume)?;
    let fade_in = seconds(params.fade_in_seconds)?;
    // Before the file load and the ID, so a call that fails changes nothing.
    if let (Some(bus), Some(mixer)) = (&bus, world.get_resource::<AudioMixer>()) {
        mixer.check_bus(bus).map_err(audio_error)?;
    }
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

pub(crate) fn stop(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: StopParams = parse(params)?;
    let fade = seconds(params.fade_seconds)?;
    let id = active_sound(world, params.id)?;
    command(world, AudioCommand::Stop { id, fade })?;
    state(world)
}

pub(crate) fn set_sound_volume(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: SoundVolumeParams = parse(params)?;
    let volume = volume(params.volume)?;
    let seconds = seconds(params.seconds)?;
    let id = active_sound(world, params.id)?;
    command(
        world,
        AudioCommand::SetSoundVolume {
            id,
            volume,
            seconds,
        },
    )?;
    state(world)
}

pub(crate) fn set_volume(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: VolumeParams = parse(params)?;
    let volume = volume(params.volume)?;
    command(world, AudioCommand::SetVolume { volume })?;
    state(world)
}

pub(crate) fn stop_bus(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: StopBusParams = parse(params)?;
    let bus = bus_name(&params.bus)?;
    let fade = seconds(params.fade_seconds)?;
    command(world, AudioCommand::StopBus { bus, fade })?;
    state(world)
}

pub(crate) fn set_bus(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let params: SetBusParams = parse(params)?;
    let args = SetBusArgs {
        bus: bus_name(&params.bus)?,
        volume: params.volume.map(volume).transpose()?,
        muted: params.muted,
        seconds: seconds(params.seconds)?,
    };
    // An Ok for a call that changes nothing would let an agent think that a fade started.
    if args.volume.is_none() {
        if args.seconds != FadeSeconds::ZERO {
            return Err(RpcErrorObject::invalid_params(
                "audio.set_bus (in MCP audio_set_bus): seconds is the fade time of volume, so it \
                 needs volume.",
            ));
        }
        if args.muted.is_none() {
            return Err(RpcErrorObject::invalid_params(
                "audio.set_bus (in MCP audio_set_bus) needs volume or muted, such as \
                 {\"bus\": \"music\", \"volume\": 0.5}.",
            ));
        }
    }
    command(world, AudioCommand::SetBus(args))?;
    state(world)
}

fn parse<T: for<'de> Deserialize<'de>>(params: Value) -> Result<T, RpcErrorObject> {
    serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)
}

/// A script ignores a sound that ended, but an agent gets told, so a wrong ID does not look like
/// a change.
fn active_sound(world: &World, id: u64) -> Result<SoundId, RpcErrorObject> {
    let id = SoundId::new(id);
    if is_sound_active(world, id) {
        Ok(id)
    } else {
        Err(RpcErrorObject::server_error(format!(
            "no sound with ID {} plays. audio.state (in MCP audio_state) lists the sounds.",
            id.get()
        )))
    }
}

fn volume(value: f32) -> Result<Volume, RpcErrorObject> {
    Volume::new(value).map_err(RpcErrorObject::invalid_params)
}

fn seconds(value: f32) -> Result<FadeSeconds, RpcErrorObject> {
    FadeSeconds::new(value).map_err(RpcErrorObject::invalid_params)
}

fn bus_name(bus: &str) -> Result<BusName, RpcErrorObject> {
    BusName::new(bus).map_err(RpcErrorObject::invalid_params)
}

#[cfg(not(target_arch = "wasm32"))]
fn wait_for_sound(world: &mut World, path: &SoundPath) -> Result<(), String> {
    use phi_asset::LoadState;
    match crate::scene_assets::wait_for_asset(world, path.asset_path())? {
        Some(LoadState::Failed(error)) => Err(error.to_string()),
        _ => Ok(()),
    }
}

fn command(world: &mut World, command: AudioCommand) -> Result<(), RpcErrorObject> {
    apply_audio_command(world, command).map_err(audio_error)
}

fn audio_error(error: AudioError) -> RpcErrorObject {
    match error {
        // The bus is a name in the params, as an unknown emitter is for particles.
        AudioError::UnknownBus { .. } => RpcErrorObject::invalid_params(error),
    }
}
