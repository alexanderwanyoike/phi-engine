/// A flag of a `phi` command. The parser, the errors and the hints use this one name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flag {
    pub name: &'static str,
    pub takes_value: bool,
}

impl Flag {
    /// A flag that a value follows.
    pub const fn value(name: &'static str) -> Self {
        Self {
            name,
            takes_value: true,
        }
    }

    /// A flag that no value follows.
    pub const fn switch(name: &'static str) -> Self {
        Self {
            name,
            takes_value: false,
        }
    }
}
