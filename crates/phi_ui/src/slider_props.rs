use serde::{Deserialize, Serialize};

use crate::UiColor;

/// A value nearer to a step than this part of a step counts as on that step, so that a rounding
/// error does not make a key skip a step.
const STEP_TOLERANCE: f32 = 1e-3;

/// The properties of a slider, such as a volume from 0 to 100. Its children are its label.
/// The position of its thumb on its track shows its value. Lengths are in UI units.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SliderProps {
    pub min: f32,
    pub max: f32,
    /// The change of one press of left or right.
    pub step: f32,
    pub value: f32,
    pub track_width: f32,
    pub background: UiColor,
    /// The colour of the filled part of the track and of the thumb.
    pub color: UiColor,
    /// The colour of the empty part of the track.
    pub track: UiColor,
    pub corner_radius: f32,
    /// The space between the edge of the slider and its label and track.
    pub padding: f32,
}

impl SliderProps {
    /// Gives the reason why the values do not make a slider.
    pub(crate) fn check(&self) -> Result<(), &'static str> {
        let numbers = [self.min, self.max, self.step, self.value];
        if !numbers.iter().all(|number| number.is_finite()) {
            Err("min, max, step and value must be finite numbers")
        } else if self.min >= self.max {
            Err("min must be less than max")
        } else if self.step <= 0.0 {
            Err("step must be more than 0")
        } else if !(self.min..=self.max).contains(&self.value) {
            Err("value must be from min to max")
        } else {
            Ok(())
        }
    }

    /// The value a number of steps from the value, on the steps from min or at max. From a
    /// value between two steps, the first step goes to the next step in the direction.
    pub(crate) fn stepped(&self, steps: f32) -> f32 {
        let from_min = (self.value - self.min) / self.step;
        let start = if steps > 0.0 {
            (from_min + STEP_TOLERANCE).floor()
        } else {
            (from_min - STEP_TOLERANCE).ceil()
        };
        // A multiple of the step has one rounding error, and a sum of steps has one for each step.
        (self.min + (start + steps) * self.step).clamp(self.min, self.max)
    }

    /// The value at a part of the track from 0 to 1. It is the nearest step from min, or max
    /// when max is nearer.
    pub(crate) fn value_at(&self, fraction: f32) -> f32 {
        let exact = self.min + fraction.clamp(0.0, 1.0) * (self.max - self.min);
        let on_step = self.min + ((exact - self.min) / self.step).round() * self.step;
        if (self.max - exact) < (on_step - exact).abs() {
            self.max
        } else {
            on_step.min(self.max)
        }
    }

    /// The part of the track from min to the value, from 0 to 1.
    pub(crate) fn fraction(&self) -> f32 {
        ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }
}
