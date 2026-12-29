use phi_core::{Entity, Time, World};
use phi_scene::{drive_pose, ClipPose, JointDrive3D, PoweredPart};

/// At full strength, a body of 15 parts holds its pose within 2 degrees, and a hit of 30 Ns turns
/// an arm 31 degrees. The frequency goes with the square root of the strength, so the stiffness
/// goes with the strength (HLDD 7.3).
const FULL_STRENGTH_HZ: f32 = 16.0;

/// Writes the drive of each powered part from its clip pose of this step, and advances the fade of
/// its difference to the clip. No value comes from the physics, so a still clip gives the same
/// bits in each step.
pub(crate) fn drive_powered_parts(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .map_or(0.0, |time| time.fixed_dt);
    let stale: Vec<Entity> = world
        .query::<JointDrive3D>()
        .into_iter()
        .filter(|&(part, _)| world.get_component::<PoweredPart>(part).is_none())
        .map(|(part, _)| part)
        .collect();
    for part in stale {
        world.remove_component::<JointDrive3D>(part);
    }
    let drives: Vec<_> = world
        .query::<PoweredPart>()
        .into_iter()
        .filter_map(|(part, powered)| {
            let ClipPose(clip) = world.get_component::<ClipPose>(part)?;
            let pose = drive_pose(world, part, clip)?;
            let (position, rotation) = powered.offset.map_or(pose, |offset| offset.apply(pose));
            let drive = JointDrive3D {
                position,
                rotation,
                frequency: FULL_STRENGTH_HZ * powered.strength.sqrt(),
            };
            let next = PoweredPart {
                offset: powered.offset.and_then(|offset| offset.after(dt)),
                ..*powered
            };
            Some((part, drive, next))
        })
        .collect();
    for (part, drive, next) in drives {
        world.insert_component(part, drive);
        world.insert_component(part, next);
    }
}
