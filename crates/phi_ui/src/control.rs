use crate::control_parts::slider_line;
use crate::{ElementProps, NavDirection, SliderProps, UiEventKind, UiRect, UiValue};

/// What the player can do with an element that can take the focus, with its value in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Control {
    Button,
    Toggle { value: bool },
    Slider(SliderProps),
}

/// The part of a control under the mouse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ControlPart {
    /// Any part that has no action of its own, such as the label.
    Body,
    /// The track of a slider, where a press or a drag sets the value.
    Track,
}

impl Control {
    /// The control of an element, or `None` for an element that cannot take the focus now.
    pub(crate) fn of(props: &ElementProps) -> Option<Self> {
        match props {
            ElementProps::Button(button) if !button.disabled => Some(Self::Button),
            ElementProps::Toggle(toggle) => Some(Self::Toggle {
                value: toggle.value,
            }),
            ElementProps::Slider(slider) => Some(Self::Slider(*slider)),
            _ => None,
        }
    }

    /// The event of the accept action or of a click on the control.
    pub(crate) fn activate(self) -> Option<UiEventKind> {
        match self {
            Self::Button => Some(UiEventKind::Press),
            Self::Toggle { value } => Some(change(UiValue::Bool(!value))),
            Self::Slider(_) => None,
        }
    }

    /// A control that left and right change. They do not move the focus from it.
    pub(crate) fn takes(self, direction: NavDirection) -> bool {
        matches!(self, Self::Slider(_))
            && matches!(direction, NavDirection::Left | NavDirection::Right)
    }

    /// The change of a direction that the control takes, if its value changes.
    pub(crate) fn step(self, direction: NavDirection) -> Option<UiEventKind> {
        let steps = match direction {
            NavDirection::Left => -1.0,
            NavDirection::Right => 1.0,
            NavDirection::Up | NavDirection::Down => return None,
        };
        match self {
            Self::Slider(slider) => changed_number(&slider, slider.stepped(steps)),
            Self::Button | Self::Toggle { .. } => None,
        }
    }

    /// The part of the control at `x` in physical pixels, for a point on the control. The track
    /// of a slider is as high as the slider, so that it is easy to hit.
    pub(crate) fn part_at(self, part: Option<UiRect>, x: f32) -> ControlPart {
        match (self, part) {
            (Self::Slider(_), Some(part)) if x >= part.x && x < part.x + part.width => {
                ControlPart::Track
            }
            _ => ControlPart::Body,
        }
    }

    /// The change of a press or a drag on the track of a slider at `x` in physical pixels.
    pub(crate) fn slide(self, part: UiRect, x: f32) -> Option<UiEventKind> {
        let Self::Slider(slider) = self else {
            return None;
        };
        let (start, length) = slider_line(part);
        let fraction = if length > 0.0 {
            (x - start) / length
        } else {
            0.0
        };
        changed_number(&slider, slider.value_at(fraction))
    }
}

fn change(value: UiValue) -> UiEventKind {
    UiEventKind::Change { value }
}

fn changed_number(slider: &SliderProps, value: f32) -> Option<UiEventKind> {
    (value != slider.value).then(|| change(UiValue::Number(value)))
}
