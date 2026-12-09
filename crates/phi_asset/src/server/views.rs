use crate::{Asset, Assets, Handle};

use super::AssetServer;

impl AssetServer {
    /// Returns an updated typed view only when one of its values changed.
    pub fn assets_if_changed<T: Asset>(&self, previous: &Assets<T>) -> Option<Assets<T>> {
        let mut count = 0;
        for entry in self.entries.values() {
            let Some((version, data)) = &entry.data else {
                continue;
            };
            let Some(data) = data.downcast_ref::<T>() else {
                continue;
            };
            count += 1;
            let matches = previous.entries.get(&Handle::new(entry.id)).is_some_and(
                |(old_version, old_data)| {
                    old_version == version && std::ptr::eq(old_data.as_ref(), data)
                },
            );
            if !matches {
                return Some(self.assets());
            }
        }
        (count != previous.entries.len()).then(|| self.assets())
    }
}
