use std::collections::BTreeMap;

use phi_asset::{AssetKind, AssetPath, AssetServer, LoadState};
use phi_core::World;
use phi_scene::{ParticleEffect, Particles};
use serde::Serialize;
use serde_json::{json, Value};

use crate::RpcErrorObject;

/// One effect file that the asset store knows.
#[derive(Serialize)]
struct EffectListing {
    path: String,
    state: &'static str,
    /// In the order of the file. A failed reload keeps the names of the last good file.
    emitters: Vec<String>,
    /// The entities with `Particles` that play this effect.
    users: Vec<u64>,
    error: Option<String>,
}

pub(crate) fn effects(world: &World) -> Result<Value, RpcErrorObject> {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return Ok(json!({ "effects": [] }));
    };
    let mut users: BTreeMap<&AssetPath, Vec<u64>> = BTreeMap::new();
    for (entity, particles) in world.query::<Particles>() {
        if let Some(path) = server.path(particles.effect) {
            users.entry(path).or_default().push(entity.to_u64());
        }
    }
    let effects = server.assets::<ParticleEffect>();
    let emitters: BTreeMap<&AssetPath, Vec<String>> = effects
        .iter()
        .filter_map(|(handle, _, effect)| {
            let names = effect.emitters().iter().map(|desc| desc.name.clone());
            Some((server.path(handle)?, names.collect()))
        })
        .collect();
    // A load in retry after a failed reload is not failed, but its error stays.
    let errors: BTreeMap<&AssetPath, String> = server
        .load_errors()
        .map(|(path, error)| (path, error.to_string()))
        .collect();
    let listings: Vec<EffectListing> = server
        .list()
        .into_iter()
        .filter(|listing| listing.path.kind() == Ok(AssetKind::Effect))
        .map(|listing| {
            let path = &listing.path;
            let mut users = users.get(path).cloned().unwrap_or_default();
            users.sort_unstable();
            EffectListing {
                path: path.to_string(),
                state: match listing.state {
                    LoadState::Loading => "loading",
                    LoadState::Ready => "ready",
                    LoadState::Failed(_) => "failed",
                },
                emitters: emitters.get(path).cloned().unwrap_or_default(),
                users,
                error: errors.get(path).cloned(),
            }
        })
        .collect();
    Ok(json!({ "effects": listings }))
}
