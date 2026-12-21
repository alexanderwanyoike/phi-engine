use std::fmt;

use phi_core::App;
use phi_engine::ui::{Anchor, ElementProps, UiColor};

use super::visible_elements::visible_elements;

/// The texts, bars and icons that the visible layers show, in the order of the interface tree.
#[derive(Debug, Default)]
pub struct Screen {
    pub texts: Vec<String>,
    /// The value of each bar, from 0 to 1.
    pub bars: Vec<f32>,
    pub icons: Vec<UiColor>,
}

impl Screen {
    /// Reads the visible layers at this anchor, or at each anchor when it is `None`.
    pub fn read(app: &App, anchor: Option<Anchor>) -> Self {
        let mut screen = Self::default();
        for element in visible_elements(app, anchor).flat_map(|(_, elements)| elements) {
            match element {
                ElementProps::Text(text) => screen.texts.push(text.content.clone()),
                ElementProps::Bar(bar) => screen.bars.push(bar.value),
                ElementProps::Icon(icon) => screen.icons.push(icon.color),
                _ => {}
            }
        }
        screen
    }

    /// True when a text on the screen has this part.
    pub fn shows(&self, part: &str) -> bool {
        self.texts.iter().any(|text| text.contains(part))
    }
}

impl fmt::Display for Screen {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "texts {:?}, bars {:?}, {} icons",
            self.texts,
            self.bars,
            self.icons.len()
        )
    }
}
