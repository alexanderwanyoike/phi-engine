use std::io::ErrorKind;

use crate::key_store::KeyStore;

/// Why a value of a page has its old text.
#[derive(Debug)]
pub(crate) enum ReplaceError {
    /// The old text has no copy, so nothing replaced it.
    KeepOld(ErrorKind),
    Write(ErrorKind),
}

/// The old text of a value that the game did not use.
pub(crate) struct UnusedText<'a> {
    pub(crate) text: &'a str,
    /// The keys for a copy. The numbers start at 1.
    pub(crate) copy_key: &'a dyn Fn(u32) -> String,
}

/// Replaces a value of a page. A text that the game did not use first gets a copy under the first
/// free key. Gives the key of that copy.
pub(crate) fn replace_value(
    store: &dyn KeyStore,
    key: &str,
    text: &str,
    unused: Option<&UnusedText>,
) -> Result<Option<String>, ReplaceError> {
    let copy = unused
        .map(|unused| keep_copy(store, unused))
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

fn keep_copy(store: &dyn KeyStore, unused: &UnusedText) -> Result<String, ErrorKind> {
    let mut number = 1;
    loop {
        let key = (unused.copy_key)(number);
        if store.get(&key)?.is_none() {
            store.set(&key, unused.text)?;
            return Ok(key);
        }
        number += 1;
    }
}
