use std::collections::BTreeMap;

use phi_asset::AssetServer;
use phi_core::World;
use phi_scene::Image;

fn image_sizes(world: &World) -> BTreeMap<String, [u32; 2]> {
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

#[derive(Default)]
pub(crate) struct ImageSizes {
    revision: Option<u64>,
    sizes: BTreeMap<String, [u32; 2]>,
    #[cfg(test)]
    scans: usize,
}

impl ImageSizes {
    pub fn snapshot(&mut self, world: &World) -> &BTreeMap<String, [u32; 2]> {
        let revision = world
            .get_resource::<AssetServer>()
            .map(AssetServer::revision);
        if self.revision == revision {
            return &self.sizes;
        }
        #[cfg(test)]
        {
            self.scans += 1;
        }
        self.sizes = image_sizes(world);
        self.revision = revision;
        &self.sizes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_new_server_revision_rebuilds_the_image_table() {
        let mut world = World::new();
        world.insert_resource(AssetServer::default());
        let mut cache = ImageSizes::default();
        assert!(cache.snapshot(&world).is_empty());
        assert!(cache.snapshot(&world).is_empty());
        assert_eq!(cache.scans, 1);
        world.insert_resource(AssetServer::default());
        assert!(cache.snapshot(&world).is_empty());
        assert_eq!(cache.scans, 2);
    }
}
