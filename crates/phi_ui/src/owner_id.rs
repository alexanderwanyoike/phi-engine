/// The script component that made an element. Only the owner can change or remove it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OwnerId(pub u64);
