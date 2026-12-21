use crate::{ContrastIssue, ElementId, ElementProps, TextSize, UiColor, UiTree};

/// WCAG 1.4.3 for body text, such as the option of a choice.
const TEXT_MINIMUM: f32 = 4.5;
/// WCAG 1.4.3 for large text and WCAG 1.4.11 for the parts of bars and controls.
const LARGE_MINIMUM: f32 = 3.0;

impl UiTree {
    /// The text, bars and controls of all layers, also hidden layers, with less contrast than
    /// WCAG requires.
    /// Text is checked against the nearest background of a row or a column. Text with no such
    /// background is on the game picture, which the interface does not know, so it is not checked.
    /// Text with an outline is checked against its outline colour, which is next to each letter.
    /// On a background, that colour is the outline drawn with its alpha over the background, so a
    /// semi-transparent outline counts as the blend that shows.
    pub fn contrast_report(&self) -> Vec<ContrastIssue> {
        let mut report = Vec::new();
        for (layer, _) in self.layers() {
            self.check_contrast(layer, None, &mut report);
        }
        report
    }

    fn check_contrast(
        &self,
        id: ElementId,
        mut background: Option<UiColor>,
        report: &mut Vec<ContrastIssue>,
    ) {
        let Some(element) = self.get(id) else {
            return;
        };
        let pairs = match &element.props {
            ElementProps::Row(container) | ElementProps::Column(container) => {
                background = container.background.or(background);
                Vec::new()
            }
            ElementProps::Button(button) => {
                background = Some(button.background);
                Vec::new()
            }
            ElementProps::Toggle(toggle) => {
                background = Some(toggle.background);
                vec![(toggle.color, toggle.background, LARGE_MINIMUM)]
            }
            ElementProps::Slider(slider) => {
                background = Some(slider.background);
                vec![
                    (slider.color, slider.track, LARGE_MINIMUM),
                    (slider.color, slider.background, LARGE_MINIMUM),
                ]
            }
            ElementProps::Choice(choice) => {
                background = Some(choice.background);
                vec![(choice.color, choice.background, TEXT_MINIMUM)]
            }
            ElementProps::Text(text) => {
                let next_to_letters = match (text.outline, background) {
                    (Some(outline), Some(back)) => Some(outline.color.over(back)),
                    (Some(outline), None) => Some(outline.color),
                    (None, back) => back,
                };
                next_to_letters
                    .map(|back| (text.color, back, text_minimum(text.size)))
                    .into_iter()
                    .collect()
            }
            ElementProps::Bar(bar) => vec![(bar.fill, bar.track, LARGE_MINIMUM)],
            ElementProps::Layer(_)
            | ElementProps::Icon(_)
            | ElementProps::Image(_)
            | ElementProps::Spacer(_) => Vec::new(),
        };
        for (front, back, minimum) in pairs {
            let ratio = front.contrast_ratio(back);
            if ratio < minimum {
                report.push(ContrastIssue {
                    element: id,
                    ratio,
                    minimum,
                });
            }
        }
        for &child in self.children(id) {
            self.check_contrast(child, background, report);
        }
    }
}

/// Large text needs a lower minimum than body text.
fn text_minimum(size: TextSize) -> f32 {
    if size.is_large() {
        LARGE_MINIMUM
    } else {
        TEXT_MINIMUM
    }
}
