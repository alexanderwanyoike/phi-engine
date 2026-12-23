use phi_core::{Vec2, World};
use phi_input::{Cursor, CursorState, InputState};
use winit::dpi::{PhysicalPosition, PhysicalSize};

/// The mouse pointer over the window.
#[derive(Debug, Default)]
pub(crate) struct WindowPointer;

impl WindowPointer {
    /// The pointer entered the window, or the window got the focus.
    pub(crate) fn expect_place(&mut self) {}

    /// The window has a new size.
    pub(crate) fn resized(&mut self, _world: &mut World, _size: PhysicalSize<u32>) {}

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

    fn input(app: &App) -> &InputState {
        app.world.get_resource::<InputState>().unwrap()
    }

    /// winit gives the place of the pointer after it enters the window, and on X11 also after
    /// the window gets the focus. A new window size or place under a still pointer makes these
    /// events, with a new position in the window.
    #[test]
    fn the_position_after_the_pointer_enters_or_the_window_gets_the_focus_is_not_a_move() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        let mut pointer = WindowPointer::default();
        let size = PhysicalSize::new(100, 100);

        pointer.expect_place();
        pointer.cursor_moved(&mut app.world, PhysicalPosition::new(75.0, 25.0), size);
        assert_eq!(input(&app).mouse_ndc(), Vec2::new(0.5, 0.5));
        assert_eq!(input(&app).mouse_moves(), 0);

        pointer.cursor_moved(&mut app.world, PhysicalPosition::new(50.0, 50.0), size);
        assert_eq!(input(&app).mouse_moves(), 1, "the next position is a move");

        pointer.expect_place();
        pointer.cursor_moved(&mut app.world, PhysicalPosition::new(25.0, 50.0), size);
        assert_eq!(input(&app).mouse_ndc(), Vec2::new(-0.5, 0.0));
        assert_eq!(input(&app).mouse_moves(), 1);
    }

    #[test]
    fn a_new_window_size_gives_the_still_pointer_its_new_place() {
        let mut app = App::new();
        app.add_plugin(InputPlugin::default());
        let mut pointer = WindowPointer::default();
        pointer.cursor_moved(
            &mut app.world,
            PhysicalPosition::new(75.0, 50.0),
            PhysicalSize::new(100, 100),
        );

        pointer.resized(&mut app.world, PhysicalSize::new(200, 100));
        assert_eq!(input(&app).mouse_ndc(), Vec2::new(-0.25, 0.0));
        assert_eq!(
            input(&app).mouse_moves(),
            1,
            "only the first position is a move"
        );
    }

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
