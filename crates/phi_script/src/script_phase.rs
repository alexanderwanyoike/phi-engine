use phi_input::InputPhase;
use serde::Serialize;

/// A step of the scripts. Its name is `phase` in the step data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum ScriptPhase {
    /// `onFixedUpdate`, once in each fixed step.
    FixedUpdate,
    /// Collision events after a fixed simulation step.
    Physics,
    /// The animation markers that the clocks of a fixed step passed.
    Markers,
    /// `onUpdate`, once in each frame.
    Update,
    /// The first step of the frame after a scene change. The scripts end their scene.
    EndScene,
}

impl ScriptPhase {
    /// The view of the buttons that the scripts get in this phase.
    pub(crate) fn input_phase(self) -> InputPhase {
        match self {
            Self::FixedUpdate | Self::Physics | Self::Markers => InputPhase::FixedStep,
            Self::Update | Self::EndScene => InputPhase::Frame,
        }
    }
}
