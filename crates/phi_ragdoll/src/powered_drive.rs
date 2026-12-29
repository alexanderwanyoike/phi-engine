use phi_core::{Entity, Time, World};
use phi_scene::{drive_pose, ClipPose, HangingPart, JointDrive3D, PoweredPart};

/// In the capture scene at full strength, the body leans at most 2 degrees with no hit, a hit of
/// 30 Ns turns an arm 15 degrees, and the body is back within 1.5 degrees of its walk 0.35 s
/// later. The frequency goes with the square root of the strength, so the stiffness goes with the
/// strength (HLDD 7.3).
const FULL_STRENGTH_HZ: f32 = 4.0;

/// Writes the drive of each powered part from its clip pose of this step, and advances the fade of
/// its difference to the clip. No value comes from the physics, so a still clip gives the same
/// bits in each step.
pub(crate) fn drive_powered_parts(world: &mut World) {
    let dt = world
        .get_resource::<Time>()
        .map_or(0.0, |time| time.fixed_dt);
    let unpowered: Vec<Entity> = world
        .query::<JointDrive3D>()
        .into_iter()
        .filter(|&(part, _)| world.get_component::<PoweredPart>(part).is_none())
        .map(|(part, _)| part)
        .collect();
    for part in unpowered {
        world.remove_component::<JointDrive3D>(part);
    }
    let drives: Vec<(Entity, PoweredPart, Option<JointDrive3D>)> = world
        .query::<PoweredPart>()
        .into_iter()
        .map(|(part, powered)| (part, *powered, drive_of(world, part, powered)))
        .collect();
    for (part, powered, drive) in drives {
        let Some(drive) = drive else {
            world.remove_component::<JointDrive3D>(part);
            continue;
        };
        let next = PoweredPart {
            offset: powered.offset.and_then(|offset| offset.after(dt)),
            ..powered
        };
        world.insert_component(part, drive);
        world.insert_component(part, next);
    }
}

fn drive_of(world: &World, part: Entity, powered: &PoweredPart) -> Option<JointDrive3D> {
    let ClipPose(clip) = world.get_component::<ClipPose>(part)?;
    let pose = drive_pose(world, part, clip)?;
    let (position, rotation) = powered.offset.map_or(pose, |offset| offset.apply(pose));
    Some(JointDrive3D {
        position,
        rotation,
        frequency: FULL_STRENGTH_HZ * powered.strength.sqrt(),
        holds_weight: world.get_component::<HangingPart>(part).is_none(),
    })
}
