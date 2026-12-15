use phi_asset::AssetServer;
use phi_core::World;
use phi_scene::PrefabLibrary;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct AssetRevisions {
    pub server: Option<u64>,
    pub library: Option<u64>,
}

impl AssetRevisions {
    pub fn read(world: &World) -> Self {
        Self {
            server: world
                .get_resource::<AssetServer>()
                .map(AssetServer::revision),
            library: world
                .get_resource::<PrefabLibrary>()
                .map(PrefabLibrary::revision),
        }
    }
}
