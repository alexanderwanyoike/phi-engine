use phi_core::World;
use phi_scene::{prefab_instance, ProjectPath};
use serde::Deserialize;
use serde_json::Value;

use crate::{ProjectFolder, RpcErrorObject};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExportArgs {
    path: String,
    id: u64,
}

/// `prefab.export`: the prefab file with the live markers of the members of one instance.
pub(crate) fn export(
    world: &World,
    project: &ProjectFolder,
    params: Value,
) -> Result<Value, RpcErrorObject> {
    let args: ExportArgs =
        serde_json::from_value(params).map_err(RpcErrorObject::invalid_params)?;
    let path = ProjectPath::new(&args.path).map_err(RpcErrorObject::invalid_params)?;
    // Only the path of a live instance is read, so the method reads no other project file.
    let instance =
        prefab_instance(world, &path, args.id).map_err(RpcErrorObject::invalid_params)?;
    let prefab = project
        .read_prefab(&path)
        .map_err(RpcErrorObject::server_error)?
        .with_instance_markers(world, &path, instance);
    serde_json::to_value(prefab).map_err(RpcErrorObject::server_error)
}
