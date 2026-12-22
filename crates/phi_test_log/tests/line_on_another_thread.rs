//! This test needs a program of its own: another capture in the same program registers a second
//! subscriber, and with two subscribers tracing asks all of them for the interest of a line.

use std::thread;

fn the_line() {
    tracing::warn!("the line of the test");
}

#[test]
fn a_line_that_another_thread_logs_first_is_in_the_capture() {
    let text = phi_test_log::log_text(|| {
        thread::spawn(the_line).join().unwrap();
        the_line();
    });

    assert_eq!(text.matches("the line of the test").count(), 1, "{text}");
}
