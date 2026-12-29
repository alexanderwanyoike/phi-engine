use thiserror::Error;

/// Why a rig cannot start a ragdoll.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RagdollError {
    #[error("PhysicsRig needs the ragdoll plugin. Set ragdoll = true in [plugins] of phi.toml.")]
    PluginOff,
    #[error(
        "entity {0} is no model with a physics rig, so it cannot start a ragdoll. Give its model \
         placement a physics_rig."
    )]
    NoRig(u64),
    #[error(
        "The part {0} has no joint, so this rig cannot start a ragdoll. Add a joint to its part \
         in physics_rig."
    )]
    PartWithoutJoint(String),
}
