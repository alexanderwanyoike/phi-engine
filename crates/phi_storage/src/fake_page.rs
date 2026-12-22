use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::rc::Rc;

use crate::key_store::KeyStore;

/// The storage of one web origin for a test. Each clone is a tab with the same storage.
#[derive(Debug, Clone)]
pub(crate) struct FakePage {
    values: Rc<RefCell<BTreeMap<String, String>>>,
    /// The largest number of bytes of all keys and values.
    quota: Rc<Cell<usize>>,
    is_blocked: Rc<Cell<bool>>,
}

impl FakePage {
    pub(crate) fn new() -> Self {
        Self {
            values: Rc::default(),
            quota: Rc::new(Cell::new(usize::MAX)),
            is_blocked: Rc::default(),
        }
    }

    /// Leaves space for this number of bytes.
    pub(crate) fn set_free_bytes(&self, free: usize) {
        self.quota.set(self.used_bytes() + free);
    }

    pub(crate) fn block(&self) {
        self.is_blocked.set(true);
    }

    pub(crate) fn put(&self, key: &str, value: &str) {
        let mut values = self.values.borrow_mut();
        values.insert(key.to_owned(), value.to_owned());
    }

    /// All keys with their values, also when the page is blocked.
    pub(crate) fn values(&self) -> BTreeMap<String, String> {
        self.values.borrow().clone()
    }

    fn used_bytes(&self) -> usize {
        let values = self.values.borrow();
        values
            .iter()
            .map(|(key, value)| key.len() + value.len())
            .sum()
    }

    fn check(&self) -> Result<(), ErrorKind> {
        if self.is_blocked.get() {
            return Err(ErrorKind::PermissionDenied);
        }
        Ok(())
    }
}

impl KeyStore for FakePage {
    fn keys(&self) -> Result<Vec<String>, ErrorKind> {
        self.check()?;
        Ok(self.values.borrow().keys().cloned().collect())
    }

    fn get(&self, key: &str) -> Result<Option<String>, ErrorKind> {
        self.check()?;
        Ok(self.values.borrow().get(key).cloned())
    }

    fn set(&self, key: &str, value: &str) -> Result<(), ErrorKind> {
        self.check()?;
        let old = self
            .values
            .borrow()
            .get(key)
            .map_or(0, |old| key.len() + old.len());
        if self.used_bytes() - old + key.len() + value.len() > self.quota.get() {
            return Err(ErrorKind::StorageFull);
        }
        self.put(key, value);
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<(), ErrorKind> {
        self.check()?;
        self.values.borrow_mut().remove(key);
        Ok(())
    }
}
