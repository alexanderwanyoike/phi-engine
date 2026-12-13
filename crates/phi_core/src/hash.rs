//! Fast hashers for the maps of the world, from Bevy (MIT OR Apache-2.0):
//! `EntityHash` from `bevy_ecs/src/entity/hash.rs`, `NoOpHash` from
//! `bevy_platform/src/hash.rs` and `TypeIdMap` from `bevy_utils/src/map.rs`. See
//! THIRD_PARTY.md. Other crates use only the maps, so that the hashers can change.

use std::any::TypeId;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};

use crate::Entity;

/// Builds an [`EntityHasher`].
#[derive(Debug, Default, Clone, Copy)]
pub struct EntityHash;

impl BuildHasher for EntityHash {
    type Hasher = EntityHasher;

    fn build_hasher(&self) -> Self::Hasher {
        EntityHasher::default()
    }
}

/// A hash for keys that write one `u64` or `i64`. It panics on a byte write and
/// keeps only the last integer write, so a key with two entities hashes badly.
#[derive(Debug, Default)]
pub struct EntityHasher {
    hash: u64,
}

impl Hasher for EntityHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.hash
    }

    fn write(&mut self, _bytes: &[u8]) {
        panic!("EntityHasher can only hash a single 64-bit integer.");
    }

    #[inline]
    fn write_u64(&mut self, bits: u64) {
        // The high 32 bits are 1/phi for Fibonacci hashing, which spreads the index into the
        // high bits that hashbrown uses for its SIMD probe on 64-bit targets. The low 32 bits keep the index, so
        // entities that spawn together stay near each other in the table. The constant has a
        // modular inverse, so two entities never get one hash.
        const UPPER_PHI: u64 = 0x9e37_79b9_0000_0001;
        self.hash = bits.wrapping_mul(UPPER_PHI);
    }
}

/// Builds a [`NoOpHasher`].
#[derive(Debug, Default, Clone, Copy)]
pub struct NoOpHash;

impl BuildHasher for NoOpHash {
    type Hasher = NoOpHasher;

    fn build_hasher(&self) -> Self::Hasher {
        NoOpHasher(0)
    }
}

/// A hash for keys that are a good hash already, such as [`TypeId`].
#[derive(Debug)]
pub struct NoOpHasher(u64);

impl Hasher for NoOpHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        // A key type that does not write one u64 still works, only slower.
        self.0 = bytes.iter().fold(self.0, |hash, byte| {
            hash.rotate_left(8).wrapping_add(u64::from(*byte))
        });
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }
}

/// A map with [`Entity`] keys.
pub type EntityHashMap<V> = HashMap<Entity, V, EntityHash>;

/// A map for trusted, engine-assigned IDs. `Hasher::write_i64` delegates to `write_u64`.
pub type EntityIdMap<V> = HashMap<i64, V, EntityHash>;

/// A set for the same IDs as [`EntityIdMap`].
pub type EntityIdSet = HashSet<i64, EntityHash>;

/// A map with [`TypeId`] keys.
pub type TypeIdMap<V> = HashMap<TypeId, V, NoOpHash>;
