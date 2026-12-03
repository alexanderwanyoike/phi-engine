use crate::control_parts::{arrow_zone, slider_line};
use crate::{ControlPart, ElementProps, NavDirection, SliderProps, UiEventKind, UiRect, UiValue};

/// What the player can do with an element that can take the focus, with its value in this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Control {
    Button,
    Toggle {
        value: bool,
    },
    Slider(SliderProps),
    /// The selected option, and the number of options.
    Choice {
        selected: usize,
        count: usize,
    },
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
            ElementProps::Choice(choice) => Some(Self::Choice {
                selected: choice.selected,
                count: choice.options.len(),
            }),
            _ => None,
        }
    }

    /// The event of the accept action or of a click on the control.
    pub(crate) fn activate(self) -> Option<UiEventKind> {
        match self {
            Self::Button => Some(UiEventKind::Press),
            Self::Toggle { value } => Some(change(UiValue::Bool(!value))),
            Self::Slider(_) | Self::Choice { .. } => None,
        }
    }

    /// A control that left and right change. They do not move the focus from it.
    pub(crate) fn takes(self, direction: NavDirection) -> bool {
        matches!(self, Self::Slider(_) | Self::Choice { .. })
            && matches!(direction, NavDirection::Left | NavDirection::Right)
    }

    /// The change of a direction that the control takes, if its value changes.
    pub(crate) fn step(self, direction: NavDirection) -> Option<UiEventKind> {
        let forward = match direction {
            NavDirection::Left => false,
            NavDirection::Right => true,
            NavDirection::Up | NavDirection::Down => return None,
        };
        match self {
            Self::Slider(slider) => {
                let steps = if forward { 1.0 } else { -1.0 };
                changed_number(&slider, slider.stepped(steps))
            }
            Self::Choice { selected, count } => {
                let next = if forward {
                    (selected + 1).min(count - 1)
                } else {
                    selected.saturating_sub(1)
                };
                (next != selected).then(|| change(UiValue::Index(next)))
            }
            Self::Button | Self::Toggle { .. } => None,
        }
    }

    /// The part of the control at `x` in physical pixels, for a point on the control. The
    /// track of a slider and the arrows of a choice are as high as the control, so that they
    /// are easy to hit.
    pub(crate) fn part_at(self, part: Option<UiRect>, x: f32, scale: f32) -> ControlPart {
        let Some(part) = part else {
            return ControlPart::Body;
        };
        let end = part.x + part.width;
        match self {
            Self::Slider(_) if x >= part.x && x < end => ControlPart::Track,
            Self::Choice { .. } if x >= part.x && x < part.x + arrow_zone(scale) => {
                ControlPart::Previous
            }
            Self::Choice { .. } if x >= end - arrow_zone(scale) && x < end => ControlPart::Next,
            _ => ControlPart::Body,
        }
    }

    /// The event of a press and a release on a part of the control.
    pub(crate) fn click(self, part: ControlPart) -> Option<UiEventKind> {
        match part {
            ControlPart::Body => self.activate(),
            ControlPart::Track => None,
            ControlPart::Previous => self.step(NavDirection::Left),
            ControlPart::Next => self.step(NavDirection::Right),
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
