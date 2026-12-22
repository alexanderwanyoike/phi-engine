use std::fmt;
use std::io::ErrorKind;

/// Text values with a key each, as `localStorage` of a page has them.
pub(crate) trait KeyStore: fmt::Debug {
    fn keys(&self) -> Result<Vec<String>, ErrorKind>;
    fn get(&self, key: &str) -> Result<Option<String>, ErrorKind>;
    /// Replaces the value completely. After an error, the old value is still there.
    fn set(&self, key: &str, value: &str) -> Result<(), ErrorKind>;
    fn remove(&self, key: &str) -> Result<(), ErrorKind>;
}
