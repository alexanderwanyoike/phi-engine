use phi_core::{Vec2, World};
use phi_input::{Cursor, CursorState, InputState};
use winit::dpi::{PhysicalPosition, PhysicalSize};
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

pub(crate) fn mouse_position(
    world: &mut World,
    position: PhysicalPosition<f64>,
    size: PhysicalSize<u32>,
) {
    #[cfg(not(target_arch = "wasm32"))]
    if world
        .get_resource::<Cursor>()
        .is_some_and(|cursor| cursor.state() == CursorState::Locked)
    {
        return;
    }
    if let Some(input) = world.get_resource_mut::<InputState>() {
        let width = size.width.max(1) as f32;
        let height = size.height.max(1) as f32;
        let nx = (position.x as f32 / width) * 2.0 - 1.0;
        let ny = 1.0 - (position.y as f32 / height) * 2.0;
        input.set_mouse_ndc(Vec2::new(nx, ny));
    }
}

#[cfg(test)]
mod tests {
    use phi_core::{App, Vec2};
    use phi_input::{Cursor, CursorMode, InputPlugin, InputState};
    #[cfg(not(target_arch = "wasm32"))]
    use winit::dpi::{PhysicalPosition, PhysicalSize};
    use winit::event::{DeviceEvent, MouseScrollDelta};

    use super::mouse_motion;
    #[cfg(not(target_arch = "wasm32"))]
    use super::mouse_position;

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

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_locked_desktop_cursor_keeps_its_position() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        mouse_position(
            &mut app.world,
            PhysicalPosition::new(50.0, 50.0),
            PhysicalSize::new(100, 100),
        );
        let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        assert!(cursor.take_lock_request());
        cursor.lock_started();
        mouse_position(
            &mut app.world,
            PhysicalPosition::new(20.0, 80.0),
            PhysicalSize::new(100, 100),
        );
        mouse_motion(
            &mut app.world,
            DeviceEvent::MouseMotion { delta: (5.0, 2.0) },
        );
        app.tick(1.0 / 60.0);
        let input = app.world.get_resource::<InputState>().unwrap();
        assert_eq!(input.mouse_ndc(), Vec2::ZERO);
        assert_eq!(input.mouse_delta(), Vec2::new(5.0, 2.0));
    }
}
