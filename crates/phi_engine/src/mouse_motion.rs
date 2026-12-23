use phi_core::{Vec2, World};
use phi_input::{Cursor, CursorState, InputState};
use winit::event::DeviceEvent;

pub(crate) fn mouse_motion(world: &mut World, event: DeviceEvent) {
    let DeviceEvent::MouseMotion { delta: (x, y) } = event else {
        return;
    };
    if world
        .get_resource::<Cursor>()
        .is_some_and(|cursor| cursor.state() == CursorState::Pending)
    {
        return;
    }
    if let Some(input) = world.get_resource_mut::<InputState>() {
        input.add_mouse_motion(Vec2::new(x as f32, y as f32));
    }
}

#[cfg(test)]
mod tests {
    use phi_core::{App, Vec2};
    use phi_input::{Cursor, CursorMode, InputPlugin, InputState};
    use winit::event::{DeviceEvent, MouseScrollDelta};

    use super::mouse_motion;

    #[test]
    fn device_mouse_motion_adds_to_the_next_frame() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        mouse_motion(
            &mut app.world,
            DeviceEvent::MouseMotion { delta: (3.5, -2.0) },
        );
        mouse_motion(
            &mut app.world,
            DeviceEvent::MouseMotion { delta: (2.0, 1.0) },
        );
        mouse_motion(
            &mut app.world,
            DeviceEvent::MouseWheel {
                delta: MouseScrollDelta::LineDelta(4.0, 4.0),
            },
        );
        app.tick(1.0 / 60.0);
        let input = app.world.get_resource::<InputState>().unwrap();
        assert_eq!(input.mouse_delta(), Vec2::new(5.5, -1.0));
    }
    #[test]
    fn pending_cursor_drops_device_motion() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        mouse_motion(
            &mut app.world,
            DeviceEvent::MouseMotion { delta: (5.0, 2.0) },
        );
        app.tick(1.0 / 60.0);
        assert_eq!(
            app.world
                .get_resource::<InputState>()
                .unwrap()
                .mouse_delta(),
            Vec2::ZERO
        );
    }
}
