//! The kind of a collider in the debug view, and the colour of its line.

use phi_core::Color;
use phi_scene::BodyKind;

/// What a collider does, as a person who reads the debug view needs to know it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColliderKind {
    Static,
    Dynamic { asleep: bool },
    Kinematic,
    Character,
    Sensor,
}

impl ColliderKind {
    /// A sensor stops nothing, so its kind wins over the kind of its body. Only a dynamic body
    /// shows that it sleeps, because a static, kinematic or character body that stands still
    /// tells a person nothing.
    pub(crate) fn new(body: BodyKind, is_character: bool, is_sensor: bool, asleep: bool) -> Self {
        match (is_sensor, is_character, body) {
            (true, _, _) => Self::Sensor,
            (false, true, _) => Self::Character,
            (false, false, BodyKind::Static) => Self::Static,
            (false, false, BodyKind::Kinematic) => Self::Kinematic,
            (false, false, BodyKind::Dynamic) => Self::Dynamic { asleep },
        }
    }

    /// Static, dynamic and kinematic use colours of the Okabe-Ito palette. The character and the
    /// sensor use lighter Okabe-Ito hues, and a sleeping body a quieter sky blue, so that each
    /// colour has a relative luminance of at least 0.3. The tests check that people with
    /// protanopia or deuteranopia can tell the six colours apart.
    pub(crate) fn colour(self) -> Color {
        let [red, green, blue] = match self {
            Self::Static => [230, 159, 0],
            Self::Dynamic { asleep: false } => [86, 180, 233],
            Self::Dynamic { asleep: true } => [125, 155, 185],
            Self::Kinematic => [240, 228, 66],
            Self::Character => [40, 200, 150],
            Self::Sensor => [240, 170, 215],
        }
        .map(|channel: u8| f32::from(channel) / 255.0);
        Color::from_srgba(red, green, blue, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_dynamic_body_shows_that_it_sleeps() {
        assert_eq!(
            ColliderKind::new(BodyKind::Kinematic, false, false, true),
            ColliderKind::Kinematic
        );
        assert_eq!(
            ColliderKind::new(BodyKind::Kinematic, true, false, true),
            ColliderKind::Character
        );
        assert_eq!(
            ColliderKind::new(BodyKind::Static, false, false, true),
            ColliderKind::Static
        );
        assert_eq!(
            ColliderKind::new(BodyKind::Dynamic, false, false, true),
            ColliderKind::Dynamic { asleep: true }
        );
    }

    #[test]
    fn a_sensor_wins_over_the_kind_of_its_body() {
        assert_eq!(
            ColliderKind::new(BodyKind::Kinematic, true, true, false),
            ColliderKind::Sensor
        );
        assert_eq!(
            ColliderKind::new(BodyKind::Dynamic, false, true, true),
            ColliderKind::Sensor
        );
    }
}
