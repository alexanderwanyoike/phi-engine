use phi_render::{Confirm, DisplayControl, DisplayError, DisplayPatch};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{Map, Value};
use thiserror::Error;

use crate::wire_display::WireDisplayMode;

/// The command of `Display.apply()`.
#[derive(Debug, Deserialize)]
#[serde(try_from = "WireApplyDisplay")]
pub struct ApplyDisplayCommand {
    patch: DisplayPatch,
    confirm: Confirm,
}

impl ApplyDisplayCommand {
    pub(crate) fn run(&self, display: &mut DisplayControl) -> Result<(), DisplayError> {
        display.apply(&self.patch, self.confirm)
    }
}

/// The values stay JSON, because JavaScript writes a number such as `NaN` as `null`. It must
/// give an error, and not count as a value that is not there.
#[derive(Deserialize)]
struct WireApplyDisplay {
    patch: Map<String, Value>,
    #[serde(default = "default_seconds")]
    confirm_seconds: Value,
}

fn default_seconds() -> Value {
    Confirm::DEFAULT_SECONDS.into()
}

impl TryFrom<WireApplyDisplay> for ApplyDisplayCommand {
    type Error = DisplayValueError;

    fn try_from(command: WireApplyDisplay) -> Result<Self, Self::Error> {
        let patch = &command.patch;
        let mode: Option<WireDisplayMode> = optional(patch, "mode")?;
        Ok(Self {
            patch: DisplayPatch {
                window_mode: optional(patch, "windowMode")?,
                mode: mode.map(Into::into),
                size: optional(patch, "size")?,
                monitor: optional(patch, "monitor")?,
                vsync: optional(patch, "vsync")?,
                frame_limit: optional(patch, "frameLimit")?,
            },
            confirm: Confirm::Within {
                seconds: read("confirmSeconds", &command.confirm_seconds)?,
            },
        })
    }
}

/// A value of a script that the display cannot read.
#[derive(Debug, Error)]
#[error("cannot use the {name} {value}: {source}")]
pub(crate) struct DisplayValueError {
    name: &'static str,
    value: Value,
    source: serde_json::Error,
}

fn optional<T: DeserializeOwned>(
    patch: &Map<String, Value>,
    name: &'static str,
) -> Result<Option<T>, DisplayValueError> {
    patch.get(name).map(|value| read(name, value)).transpose()
}

fn read<T: DeserializeOwned>(name: &'static str, value: &Value) -> Result<T, DisplayValueError> {
    T::deserialize(value).map_err(|source| DisplayValueError {
        name,
        value: value.clone(),
        source,
    })
}
