use std::collections::BTreeMap;

use phi_asset::AssetServer;
use phi_core::World;
use phi_scene::Image;

pub(crate) fn image_sizes(world: &World) -> BTreeMap<String, [u32; 2]> {
    let Some(server) = world.get_resource::<AssetServer>() else {
        return BTreeMap::new();
    };
    server
        .assets::<Image>()
        .iter()
        .filter_map(|(handle, _, image)| {
            server
                .path(handle)
                .map(|path| (path.to_string(), [image.width(), image.height()]))
        })
        .collect()
}
