use crate::{ContrastIssue, ElementId, ElementProps, TextSize, UiColor, UiTree};

/// WCAG 1.4.3 for body text.
const TEXT_MINIMUM: f32 = 4.5;
/// WCAG 1.4.3 for large text and WCAG 1.4.11 for the parts of bars and controls.
const LARGE_MINIMUM: f32 = 3.0;

impl UiTree {
    /// The text and bars of all layers, also hidden layers, with less contrast than WCAG requires.
    /// Text is checked against the nearest background of a row or a column. Text with no such
    /// background is on the game picture, which the interface does not know, so it is not checked.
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
        let pair = match &element.props {
            ElementProps::Row(container) | ElementProps::Column(container) => {
                background = container.background.or(background);
                None
            }
            ElementProps::Button(button) => {
                background = Some(button.background);
                None
            }
            ElementProps::Text(text) => {
                background.map(|back| (text.color, back, text_minimum(text.size)))
            }
            ElementProps::Bar(bar) => Some((bar.fill, bar.track, LARGE_MINIMUM)),
            ElementProps::Layer(_) | ElementProps::Icon(_) | ElementProps::Spacer(_) => None,
        };
        if let Some((front, back, minimum)) = pair {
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

/// Heading and title are large text in WCAG terms. Body text is not, so it needs the higher minimum.
fn text_minimum(size: TextSize) -> f32 {
    match size {
        TextSize::Body => TEXT_MINIMUM,
        TextSize::Heading | TextSize::Title => LARGE_MINIMUM,
    }
}
