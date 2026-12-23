use phi_core::{Vec2, World};
use phi_input::{Cursor, CursorState, InputState};
use winit::dpi::{PhysicalPosition, PhysicalSize};

/// The mouse pointer over the window.
#[derive(Debug, Default)]
pub(crate) struct WindowPointer;

impl WindowPointer {
    /// The position from a `CursorMoved` event of winit.
    pub(crate) fn cursor_moved(
        &mut self,
        world: &mut World,
        position: PhysicalPosition<f64>,
        size: PhysicalSize<u32>,
    ) {
        if world
            .get_resource::<Cursor>()
            .is_some_and(|cursor| cursor.state() == CursorState::Locked)
        {
            return;
        }
        if let Some(input) = world.get_resource_mut::<InputState>() {
            input.set_mouse_ndc(ndc(position, size));
        }
    }
}

fn ndc(position: PhysicalPosition<f64>, size: PhysicalSize<u32>) -> Vec2 {
    let width = size.width.max(1) as f32;
    let height = size.height.max(1) as f32;
    Vec2::new(
        (position.x as f32 / width) * 2.0 - 1.0,
        1.0 - (position.y as f32 / height) * 2.0,
    )
}

#[cfg(test)]
mod tests {
    use phi_core::{App, Vec2};
    use phi_input::{Cursor, CursorMode, InputPlugin, InputState};
    use winit::dpi::{PhysicalPosition, PhysicalSize};
    use winit::event::DeviceEvent;

    use super::WindowPointer;
    use crate::mouse_motion::mouse_motion;

    #[test]
    fn the_locked_cursor_keeps_its_position() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        let mut pointer = WindowPointer::default();
        pointer.cursor_moved(
            &mut app.world,
            PhysicalPosition::new(50.0, 50.0),
            PhysicalSize::new(100, 100),
        );
        let cursor = app.world.get_resource_mut::<Cursor>().unwrap();
        cursor.use_window_host();
        cursor.set_mode(CursorMode::Locked, true);
        assert!(cursor.take_lock_request());
        cursor.lock_started();
        pointer.cursor_moved(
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
