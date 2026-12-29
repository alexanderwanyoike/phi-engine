use phi_core::{Entity, World};

use super::{joined_body, Joint};

/// The space of the `JointDrive3D` of a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriveSpace {
    /// The joined body of an enabled joint.
    Joined(Entity),
    World,
}

impl DriveSpace {
    /// `None` for a part with an enabled joint and no joined body, which has no drive.
    pub fn of(world: &World, part: Entity) -> Option<Self> {
        let has_enabled_joint = world
            .get_component::<Joint>(part)
            .is_some_and(|joint| joint.enabled);
        if has_enabled_joint {
            joined_body(world, part).map(Self::Joined)
        } else {
            Some(Self::World)
        }
    }
}
