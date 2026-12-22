use std::num::NonZeroU32;

use phi_core::World;
use phi_storage::{LoadedSave, SaveData, SaveName, SlotId, Storage};
use serde::Deserialize;
use serde_json::value::to_raw_value;
use serde_json::{json, Value};

use crate::save_entry::SaveEntry;
use crate::RpcErrorObject;

#[derive(Deserialize)]
struct SlotParams {
    file: String,
    #[serde(default = "main_slot")]
    slot: String,
}

#[derive(Deserialize)]
struct WriteParams {
    #[serde(flatten)]
    slot: SlotParams,
    version: NonZeroU32,
    data: Value,
}

/// The slot that `SaveFile` of a script uses when it gives no slot.
fn main_slot() -> String {
    "main".to_owned()
}

pub(crate) fn list(world: &mut World) -> Result<Value, RpcErrorObject> {
    let storage = current_storage(world);
    let ids = storage.slots().map(|(id, _)| id);
    let saves: Vec<_> = ids.map(|id| SaveEntry::read(storage, id)).collect();
    let unlisted = storage.unseen().into_iter();
    let unlisted: Vec<_> = unlisted
        .map(|unseen| {
            json!({ "file": unseen.file.as_ref().map(SaveName::as_str), "reason": unseen.reason })
        })
        .collect();
    Ok(json!({ "saves": saves, "unlisted": unlisted }))
}

pub(crate) fn read(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let id = slot_id(&parse(params)?)?;
    let storage = current_storage(world);
    let data = match storage.load(&id).map_err(RpcErrorObject::server_error)? {
        LoadedSave::Good(save) => {
            serde_json::from_str(save.data.get()).map_err(RpcErrorObject::server_error)?
        }
        _ => Value::Null,
    };
    let mut answer = entry(storage, &id)?;
    answer["data"] = data;
    Ok(answer)
}

/// The store makes the same checks as for a save of a script.
pub(crate) fn write(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let WriteParams {
        slot,
        version,
        data,
    } = parse(params)?;
    let id = slot_id(&slot)?;
    let data = to_raw_value(&data).map_err(RpcErrorObject::server_error)?;
    let storage = current_storage(world);
    storage
        .write(id.clone(), SaveData { version, data })
        .map_err(RpcErrorObject::server_error)?;
    entry(storage, &id)
}

pub(crate) fn delete(world: &mut World, params: Value) -> Result<Value, RpcErrorObject> {
    let id = slot_id(&parse(params)?)?;
    let storage = current_storage(world);
    storage.delete(&id).map_err(RpcErrorObject::server_error)?;
    entry(storage, &id)
}

/// The store with the results of its writes, also when the game does not step.
fn current_storage(world: &mut World) -> &mut Storage {
    let storage = world.resource_or_default::<Storage>();
    storage.poll();
    storage
}

fn entry(storage: &Storage, id: &SlotId) -> Result<Value, RpcErrorObject> {
    serde_json::to_value(SaveEntry::read(storage, id)).map_err(RpcErrorObject::server_error)
}

fn parse<T: serde::de::DeserializeOwned>(params: Value) -> Result<T, RpcErrorObject> {
    serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)
}

fn slot_id(params: &SlotParams) -> Result<SlotId, RpcErrorObject> {
    let name = |name: &str| name.parse().map_err(RpcErrorObject::invalid_params);
    Ok(SlotId {
        file: name(&params.file)?,
        slot: name(&params.slot)?,
    })
}
