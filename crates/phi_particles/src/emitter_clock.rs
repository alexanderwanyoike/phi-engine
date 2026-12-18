use phi_scene::ParticleBurst;

/// The time of an emitter in its cycle.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct EmitterClock {
    time: f32,
    ended: bool,
}

/// What one step of the clock gives to the spawn.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct ClockStep {
    /// The part of the step in which the emitter emits.
    pub(crate) active: f32,
    /// The count of each burst that fired, and the time from the burst to the end of the step.
    pub(crate) bursts: Vec<(u32, f32)>,
}

impl EmitterClock {
    /// A duration with no loop ended, so the clock gives no more active time.
    pub(crate) fn ended(&self) -> bool {
        self.ended
    }

    /// A burst fires in the step that starts at or passes its time. So a burst at time 0 fires
    /// in the first step of each cycle, and no burst fires twice.
    pub(crate) fn advance(
        &mut self,
        dt: f32,
        duration: Option<f32>,
        looping: bool,
        bursts: &[ParticleBurst],
    ) -> ClockStep {
        match duration {
            Some(duration) => self.advance_in_cycle(dt, duration, looping, bursts),
            None => self.advance_with_no_end(dt, bursts),
        }
    }

    /// With no end, a subtraction from the time would lose the precision of `dt` as the time
    /// grows. So the whole step is active, and the time stops after the last burst.
    fn advance_with_no_end(&mut self, dt: f32, bursts: &[ParticleBurst]) -> ClockStep {
        let mut step = ClockStep {
            active: dt,
            bursts: Vec::new(),
        };
        let end = self.time + dt;
        for burst in bursts {
            if (self.time..end).contains(&burst.time) {
                step.bursts
                    .push((burst.count, dt - (burst.time - self.time)));
            }
        }
        if bursts.iter().any(|burst| burst.time >= self.time) {
            self.time = end;
        }
        step
    }

    /// The time stays from 0 to `duration`, so it keeps its precision.
    fn advance_in_cycle(
        &mut self,
        dt: f32,
        duration: f32,
        looping: bool,
        bursts: &[ParticleBurst],
    ) -> ClockStep {
        let mut step = ClockStep::default();
        let mut elapsed = 0.0;
        while !self.ended && elapsed < dt {
            let end = duration.min(self.time + (dt - elapsed));
            for burst in bursts {
                if (self.time..end).contains(&burst.time) {
                    let age = dt - (elapsed + burst.time - self.time);
                    step.bursts.push((burst.count, age));
                }
            }
            let next = elapsed + (end - self.time);
            step.active += end - self.time;
            if end < duration {
                self.time = end;
            } else if looping {
                self.time = 0.0;
            } else {
                self.time = duration;
                self.ended = true;
            }
            // A cycle shorter than the precision of the step time cannot advance the step.
            if next == elapsed {
                break;
            }
            elapsed = next;
        }
        step
    }
}

#[cfg(test)]
mod tests {
    use super::EmitterClock;

    #[test]
    fn an_emitter_with_no_duration_keeps_its_rate_after_a_long_time() {
        let mut clock = EmitterClock {
            time: 1_048_576.0,
            ended: false,
        };
        let dt = 1.0 / 60.0;
        for _ in 0..3 {
            assert_eq!(clock.advance(dt, None, false, &[]).active, dt);
        }
    }
}
