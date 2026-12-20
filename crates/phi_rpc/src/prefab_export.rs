use phi_core::{Entity, World};
use phi_scene::ProjectPath;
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
    let prefab = project
        .read_prefab(&path)
        .map_err(RpcErrorObject::server_error)?
        .with_instance_markers(world, &path, Entity::from_u64(args.id));
    serde_json::to_value(prefab).map_err(RpcErrorObject::server_error)
}
