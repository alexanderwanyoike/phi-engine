//! A headless app moves the pulses on with the time of each frame.

use phi_core::App;
use phi_input::{
    vibrate, GamepadBackend, InputPlugin, MotorLevels, Pulse, Vibration, VibrationStatus,
};

fn motors(app: &App) -> MotorLevels {
    app.world.get_resource::<Vibration>().unwrap().motors()
}

#[test]
fn a_headless_app_moves_the_pulses_on_with_the_time_of_each_frame() {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default());
    app.world.remove_resource::<GamepadBackend>();
    let vibration = app.world.get_resource_mut::<Vibration>().unwrap();
    vibration.set_pad(VibrationStatus::Ready);
    let levels = MotorLevels::new(0.5, 0.5).unwrap();
    vibrate(&mut app.world, Pulse::new(levels, 0.1).unwrap());

    app.step_frames(6, 1.0 / 60.0);
    assert_eq!(motors(&app), levels);

    app.tick(1.0 / 60.0);
    assert_eq!(motors(&app), MotorLevels::ZERO);
}

#[test]
fn a_window_host_moves_the_pulses_on_itself() {
    let mut app = App::new();
    app.add_plugin(InputPlugin::default());
    app.world.remove_resource::<GamepadBackend>();
    let vibration = app.world.get_resource_mut::<Vibration>().unwrap();
    vibration.use_window_host();
    vibration.set_pad(VibrationStatus::Ready);
    let levels = MotorLevels::new(0.5, 0.5).unwrap();
    vibrate(&mut app.world, Pulse::new(levels, 0.1).unwrap());

    app.step_frames(3, 1.0 / 60.0);

    assert_eq!(motors(&app), MotorLevels::ZERO);
}
