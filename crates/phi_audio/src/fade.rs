use std::f64::consts::FRAC_PI_2;

/// An `f32` frame time can round down (1/50 s does), so the sum of a whole number of frames can
/// be just below the time of a fade or a file.
pub(crate) const CLOCK_TOLERANCE: f64 = 1e-6;

/// A change of volume over a time on the frame clock.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fade {
    from: f32,
    to: f32,
    seconds: f64,
    /// f64, so that the sum of many frame times has no drift over a long fade.
    elapsed: f64,
}

impl Fade {
    pub(crate) fn new(from: f32, to: f32, seconds: f32) -> Self {
        Self {
            from,
            to,
            seconds: f64::from(seconds),
            elapsed: 0.0,
        }
    }

    /// The equal power curve, in the power form of the Firewheel `EqualPower3dB` curve.
    pub(crate) fn value(&self) -> f32 {
        let progress = (self.elapsed / self.seconds).clamp(0.0, 1.0);
        let share = (FRAC_PI_2 * progress).sin().powi(2);
        let from = f64::from(self.from).powi(2) * (1.0 - share);
        let to = f64::from(self.to).powi(2) * share;
        (from + to).sqrt() as f32
    }

    pub(crate) fn advance(&mut self, delta: f32) {
        self.elapsed += f64::from(delta);
    }

    pub(crate) fn seconds_left(&self) -> f32 {
        (self.seconds - self.elapsed).max(0.0) as f32
    }

    pub(crate) fn is_done(&self) -> bool {
        self.elapsed + CLOCK_TOLERANCE >= self.seconds
    }
}
