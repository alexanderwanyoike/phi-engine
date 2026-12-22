use std::process::{Child, ExitStatus};
use std::thread::sleep;
use std::time::{Duration, Instant};

pub const TIME_LIMIT: Duration = Duration::from_secs(60);

/// A program that ends with the test.
pub struct Running(pub Child);

impl Running {
    pub fn has_ended(&mut self) -> bool {
        let state = self.0.try_wait().expect("the state of the program");
        state.is_some()
    }

    pub fn wait_for_end(&mut self) -> ExitStatus {
        let start = Instant::now();
        while !self.has_ended() {
            assert!(start.elapsed() < TIME_LIMIT, "the program did not end");
            sleep(Duration::from_millis(20));
        }
        self.0.wait().expect("the state of the program")
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        // The program can end before the test does.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
