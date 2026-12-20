use serde::{Deserialize, Serialize};

use crate::{FontPath, UiColor};

/// The properties of a choice, such as a text size of 100%, 150% or 200%. Its children are
/// its label. It shows the selected option between two arrows. Lengths are in UI units.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChoiceProps {
    pub options: Vec<String>,
    /// The index of the selected option.
    pub selected: usize,
    pub background: UiColor,
    /// The colour of the option and the arrows.
    pub color: UiColor,
    pub corner_radius: f32,
    /// The space between the edge of the choice and its label and option.
    pub padding: f32,
    /// The font of the options. None is the engine font. The label is a text child with its own
    /// font.
    #[serde(default)]
    pub font: Option<FontPath>,
}

impl ChoiceProps {
    /// Gives the reason why the values do not make a choice.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        if self.options.is_empty() {
            Err("options must have at least one option")
        } else if self.selected >= self.options.len() {
            Err("selected must be the index of an option")
        } else {
            Ok(())
        }
    }

    /// There is an option before the selected option.
    pub(crate) fn has_previous(&self) -> bool {
        self.selected > 0
    }

    /// There is an option after the selected option.
    pub(crate) fn has_next(&self) -> bool {
        self.selected + 1 < self.options.len()
    }
}
