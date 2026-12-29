use thiserror::Error;

/// Why a rig cannot start or stop a ragdoll.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum RagdollError {
    #[error("PhysicsRig needs the ragdoll plugin. Set ragdoll = true in [plugins] of phi.toml.")]
    PluginOff,
    #[error(
        "entity {0} is no model with a physics rig, so it has no ragdoll. Give its model placement \
         a physics_rig."
    )]
    NoRig(u64),
    #[error(
        "The part {0} has no joint, so this rig cannot start a ragdoll. Add a joint to its part \
         in physics_rig."
    )]
    PartWithoutJoint(String),
    #[error("The rig of {model} has no part on {bone}. It has {}.", bone_list(.parts))]
    NoPartOn {
        model: String,
        bone: String,
        /// The bones of the parts, in the order of the rig.
        parts: Vec<String>,
    },
    #[error("StartRagdoll needs a finite strength from 0 to 1. It got {0}.")]
    Strength(f32),
    #[error("StopRagdoll needs a finite blend time of 0 or more seconds. It got {0}.")]
    BlendTime(f32),
}

fn bone_list(parts: &[String]) -> String {
    if parts.is_empty() {
        "no parts".to_owned()
    } else {
        parts.join(", ")
    }
}
