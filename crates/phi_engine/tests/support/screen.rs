use std::fmt;

use phi_core::App;
use phi_engine::ui::{Anchor, ElementId, ElementProps, UiColor, UiTree};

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
        let tree = app
            .world
            .get_resource::<UiTree>()
            .expect("the app has an interface tree");
        let mut screen = Self::default();
        tree.layers()
            .filter(|(_, layer)| layer.visible && anchor.is_none_or(|a| a == layer.anchor))
            .for_each(|(id, _)| screen.add(tree, id));
        screen
    }

    fn add(&mut self, tree: &UiTree, id: ElementId) {
        match &tree.get(id).expect("each child is in the tree").props {
            ElementProps::Text(text) => self.texts.push(text.content.clone()),
            ElementProps::Bar(bar) => self.bars.push(bar.value),
            ElementProps::Icon(icon) => self.icons.push(icon.color),
            _ => {}
        }
        for &child in tree.children(id) {
            self.add(tree, child);
        }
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
