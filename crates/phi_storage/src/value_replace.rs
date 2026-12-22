use std::io::ErrorKind;

use crate::key_store::KeyStore;

/// Why a value of a page has its old text.
#[derive(Debug)]
pub(crate) enum ReplaceError {
    /// The old text has no copy, so nothing replaced it.
    KeepOld(ErrorKind),
    Write(ErrorKind),
}

/// Replaces a value of a page. An `old` text that the game could not use first gets a copy under
/// the first free key of `copy_key`, which counts from 1. Gives the key of that copy.
pub(crate) fn replace_value(
    store: &dyn KeyStore,
    key: &str,
    text: &str,
    old: Option<&str>,
    copy_key: impl Fn(u32) -> String,
) -> Result<Option<String>, ReplaceError> {
    let copy = old
        .map(|old| keep_copy(store, old, copy_key))
        .transpose()
        .map_err(ReplaceError::KeepOld)?;
    if let Err(reason) = store.set(key, text) {
        // The old value is still in its place. Without this, each later attempt leaves one more
        // copy.
        if let Some(copy) = copy {
            if let Err(reason) = store.remove(&copy) {
                tracing::warn!(key = copy, %reason, "Cannot delete the copy of the old value");
            }
        }
        return Err(ReplaceError::Write(reason));
    }
    Ok(copy)
}

fn keep_copy(
    store: &dyn KeyStore,
    text: &str,
    copy_key: impl Fn(u32) -> String,
) -> Result<String, ErrorKind> {
    let mut number = 1;
    loop {
        let key = copy_key(number);
        if store.get(&key)?.is_none() {
            store.set(&key, text)?;
            return Ok(key);
        }
        number += 1;
    }
}
