use phi_core::Vec3;
use serde::{Deserialize, Serialize};

use super::joint::{DEFAULT_BALL_AXIS, HINGE_AXIS_2D};
use super::{Joint, JointKind, JointPose, PhysicsDimension};

/// The `joint` field of an entity in a scene or prefab file. The lists keep each count of numbers,
/// so that an error can tell which count is correct in 2D or 3D.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JointFile {
    pub kind: JointKindName,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchor: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub axis: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits_degrees: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limits: Option<Vec<f32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub swing_degrees: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub twist_degrees: Option<Vec<f32>>,
    /// The pose where each free angle and distance is 0. The export writes it for a joint that is
    /// not in this pose.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rest: Option<JointPose>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JointKindName {
    Fixed,
    Hinge,
    Ball,
    Slider,
}

/// A joint field that the body cannot use.
pub(super) struct JointFieldError {
    pub field: &'static str,
    pub message: String,
}

fn enabled() -> bool {
    true
}

fn is_enabled(enabled: &bool) -> bool {
    *enabled
}

impl JointKindName {
    fn with_article(self) -> &'static str {
        match self {
            Self::Fixed => "a fixed joint",
            Self::Hinge => "a hinge",
            Self::Ball => "a ball",
            Self::Slider => "a slider",
        }
    }

    /// The fields that not each kind has.
    fn own_fields(self) -> &'static [&'static str] {
        match self {
            Self::Fixed => &[],
            Self::Hinge => &["axis", "limits_degrees"],
            Self::Ball => &["axis", "swing_degrees", "twist_degrees"],
            Self::Slider => &["axis", "limits"],
        }
    }
}

impl JointFile {
    pub(super) fn new(kind: JointKindName) -> Self {
        Self {
            kind,
            enabled: true,
            anchor: None,
            axis: None,
            limits_degrees: None,
            limits: None,
            swing_degrees: None,
            twist_degrees: None,
            rest: None,
        }
    }

    /// This joint with another kind. The fields that the new kind does not have go away.
    #[must_use]
    pub fn with_kind(self, kind: JointKindName, dimension: PhysicsDimension) -> Self {
        let has = |field| kind.own_fields().contains(&field);
        let has_axis =
            has("axis") && !(kind == JointKindName::Hinge && dimension == PhysicsDimension::Two);
        Self {
            kind,
            axis: self.axis.filter(|_| has_axis),
            limits_degrees: self.limits_degrees.filter(|_| has("limits_degrees")),
            limits: self.limits.filter(|_| has("limits")),
            swing_degrees: self.swing_degrees.filter(|_| has("swing_degrees")),
            twist_degrees: self.twist_degrees.filter(|_| has("twist_degrees")),
            ..self
        }
    }

    /// Checks each field for a body in `dimension`.
    pub(super) fn check(&self, dimension: PhysicsDimension) -> Result<(), JointFieldError> {
        let in_2d = dimension == PhysicsDimension::Two;
        if in_2d && self.kind == JointKindName::Ball {
            return Err(error(
                "kind",
                "a 2D joint cannot be a ball. Use fixed, hinge or slider",
            ));
        }
        self.check_fields_of_kind(in_2d)?;
        if let Some(anchor) = &self.anchor {
            check_vector("anchor", anchor, dimension)?;
        }
        self.check_axis(dimension)?;
        for (field, limits) in [
            ("limits_degrees", &self.limits_degrees),
            ("twist_degrees", &self.twist_degrees),
        ] {
            if let Some(limits) = limits {
                check_angles(field, limits)?;
            }
        }
        if let Some(limits) = &self.limits {
            check_distances(limits)?;
        }
        if let Some(swing) = self.swing_degrees {
            if !(1.0..=180.0).contains(&swing) {
                return Err(error(
                    "swing_degrees",
                    format!(
                        "needs an angle from 1 to 180. For a joint that only twists, use a \
                         hinge. It got {swing}"
                    ),
                ));
            }
        }
        match self.rest {
            Some(rest) => rest
                .check(dimension)
                .map_err(|message| error("rest", message)),
            None => Ok(()),
        }
    }

    fn check_fields_of_kind(&self, in_2d: bool) -> Result<(), JointFieldError> {
        if in_2d && self.kind == JointKindName::Hinge && self.axis.is_some() {
            return Err(error("axis", "a 2D hinge has no axis"));
        }
        for (field, present) in [
            ("axis", self.axis.is_some()),
            ("limits_degrees", self.limits_degrees.is_some()),
            ("limits", self.limits.is_some()),
            ("swing_degrees", self.swing_degrees.is_some()),
            ("twist_degrees", self.twist_degrees.is_some()),
        ] {
            if present && !self.kind.own_fields().contains(&field) {
                let kind = self.kind.with_article();
                return Err(error(field, format!("{kind} has no {field}")));
            }
        }
        Ok(())
    }

    fn check_axis(&self, dimension: PhysicsDimension) -> Result<(), JointFieldError> {
        if let Some(axis) = &self.axis {
            check_vector("axis", axis, dimension)?;
            return if vector(axis).try_normalize().is_none() {
                Err(error("axis", "the axis must not be zero"))
            } else {
                Ok(())
            };
        }
        let example = match (self.kind, dimension) {
            (JointKindName::Hinge, PhysicsDimension::Three) => "[0, 0, 1]",
            (JointKindName::Slider, PhysicsDimension::Three) => "[1, 0, 0]",
            (JointKindName::Slider, PhysicsDimension::Two) => "[1, 0]",
            _ => return Ok(()),
        };
        let kind = self.kind.with_article();
        Err(error(
            "axis",
            format!("{kind} needs an axis, such as {example}"),
        ))
    }

    /// The live joint of a file that passed `check`.
    pub(crate) fn to_joint(&self) -> Joint {
        let axis = self.axis.as_deref().map(vector);
        let kind = match self.kind {
            JointKindName::Fixed => JointKind::Fixed,
            JointKindName::Hinge => JointKind::Hinge {
                axis: axis.unwrap_or(HINGE_AXIS_2D),
                limits_degrees: self.limits_degrees.as_deref().map(pair),
            },
            JointKindName::Ball => JointKind::Ball {
                axis: axis.unwrap_or(DEFAULT_BALL_AXIS),
                swing_degrees: self.swing_degrees,
                twist_degrees: self.twist_degrees.as_deref().map(pair),
            },
            JointKindName::Slider => JointKind::Slider {
                axis: axis.expect("the checked slider has an axis"),
                limits: self.limits.as_deref().map(pair),
            },
        };
        Joint {
            enabled: self.enabled,
            anchor: self.anchor.as_deref().map_or(Vec3::ZERO, vector),
            kind,
        }
    }
}

fn error(field: &'static str, message: impl Into<String>) -> JointFieldError {
    JointFieldError {
        field,
        message: message.into(),
    }
}

fn check_vector(
    field: &'static str,
    numbers: &[f32],
    dimension: PhysicsDimension,
) -> Result<(), JointFieldError> {
    let (count, physics) = match dimension {
        PhysicsDimension::Two => (2, "2D"),
        PhysicsDimension::Three => (3, "3D"),
    };
    let found = if numbers.len() != count {
        numbers.len().to_string()
    } else if numbers.iter().all(|number| number.is_finite()) {
        return Ok(());
    } else {
        list(numbers)
    };
    Err(error(
        field,
        format!(
            "needs {count} finite numbers, because the body is in {physics} physics. It got {found}"
        ),
    ))
}

fn check_angles(field: &'static str, limits: &[f32]) -> Result<(), JointFieldError> {
    match limits {
        [min, max] if -180.0 <= *min && min < max && *max <= 180.0 => Ok(()),
        _ => Err(error(
            field,
            format!(
                "needs two angles from -180 to 180 with the smaller angle first, such as \
                 [-80, 10]. It got {}",
                list(limits)
            ),
        )),
    }
}

fn check_distances(limits: &[f32]) -> Result<(), JointFieldError> {
    match limits {
        [min, max] if min.is_finite() && max.is_finite() && min < max => Ok(()),
        _ => Err(error(
            "limits",
            format!(
                "needs two finite distances with the smaller distance first, such as [0, 1.5]. \
                 It got {}",
                list(limits)
            ),
        )),
    }
}

fn list(numbers: &[f32]) -> String {
    let numbers: Vec<_> = numbers.iter().map(f32::to_string).collect();
    format!("[{}]", numbers.join(", "))
}

fn vector(numbers: &[f32]) -> Vec3 {
    match *numbers {
        [x, y] => Vec3::new(x, y, 0.0),
        [x, y, z] => Vec3::new(x, y, z),
        _ => unreachable!("the checked vector has 2 or 3 numbers"),
    }
}

fn pair(numbers: &[f32]) -> [f32; 2] {
    numbers
        .try_into()
        .expect("the checked limits have 2 numbers")
}
