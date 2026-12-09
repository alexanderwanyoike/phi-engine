use phi_audio::{AudioOutput, AudioStats};
use phi_core::World;

pub(crate) fn resume_audio(world: &mut World) {
    let Some(output) = world.get_resource_mut::<AudioOutput>() else {
        return;
    };
    let available = output.resume();
    if let Some(stats) = world.get_resource_mut::<AudioStats>() {
        stats.hardware_available = available;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gesture_does_not_install_the_audio_plugin() {
        let mut world = World::new();
        resume_audio(&mut world);
        assert!(world.get_resource::<AudioOutput>().is_none());
        assert!(world.get_resource::<AudioStats>().is_none());
    }

    #[test]
    fn a_gesture_does_not_add_missing_audio_stats() {
        let mut world = World::new();
        world.insert_resource(AudioOutput::default());
        resume_audio(&mut world);
        assert!(world.get_resource::<AudioStats>().is_none());
    }

    #[test]
    fn a_gesture_updates_existing_audio_stats() {
        let mut world = World::new();
        world.insert_resource(AudioOutput::default());
        world.insert_resource(AudioStats {
            hardware_available: true,
            ..Default::default()
        });
        resume_audio(&mut world);
        assert!(
            !world
                .get_resource::<AudioStats>()
                .unwrap()
                .hardware_available
        );
    }
}
