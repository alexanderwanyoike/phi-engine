use std::collections::HashMap;
use std::hash::Hash;

/// Groups values by key, in the order in which each key first comes. Each `HashMap` has its own
/// seed, so the iteration of a map gives a new order each time.
pub(crate) struct FirstSeenGroups<K, V> {
    index: HashMap<K, usize>,
    groups: Vec<(K, Vec<V>)>,
}

impl<K: Copy + Eq + Hash, V> FirstSeenGroups<K, V> {
    pub(crate) fn new() -> Self {
        Self {
            index: HashMap::new(),
            groups: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, key: K, value: V) {
        let groups = &mut self.groups;
        let index = *self.index.entry(key).or_insert_with(|| {
            groups.push((key, Vec::new()));
            groups.len() - 1
        });
        groups[index].1.push(value);
    }
}

impl<K, V> IntoIterator for FirstSeenGroups<K, V> {
    type Item = (K, Vec<V>);
    type IntoIter = std::vec::IntoIter<(K, Vec<V>)>;

    fn into_iter(self) -> Self::IntoIter {
        self.groups.into_iter()
    }
}
