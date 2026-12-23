//! Adapted from `rumble.rs` of `bevy_gilrs` in Bevy v0.19.0
//! (https://github.com/bevyengine/bevy/blob/v0.19.0/crates/bevy_gilrs/src/rumble.rs),
//! MIT or Apache 2.0. Bevy v0.19.0 uses a `Strong` part with no scheduling for the weak motor,
//! and Phi uses `Weak` with the same scheduling as the strong motor. Phi also adds a delay to
//! each part, so that the effect does not start again at its end.

use std::time::Duration;

use gilrs::ff::{BaseEffect, BaseEffectType, Envelope, Repeat, Replay, Ticks};

use crate::motor_levels::MotorLevels;

/// The time of one tick of the gilrs thread.
const GILRS_TICK_MS: u32 = 50;

/// The parts of one gilrs effect and its time.
#[derive(Debug, PartialEq)]
pub(crate) struct RumbleEffect {
    pub(crate) parts: [BaseEffect; 2],
    pub(crate) repeat: Repeat,
}

impl RumbleEffect {
    /// A `Strong` part for the low motor and a `Weak` part for the high motor.
    pub(crate) fn new(levels: MotorLevels, seconds: f32) -> Self {
        // `Ticks::from(Duration)` cuts the time to whole milliseconds, and a part of 0 ticks fails a
        // debug check of gilrs in its own thread. Microseconds keep 0.2 s at 200 ms.
        let millis = Duration::from_secs_f32(seconds).as_micros().div_ceil(1000);
        let time = Ticks::from_ms(u32::try_from(millis).unwrap_or(u32::MAX).max(1));
        // A part plays again from its start after `play_for + with_delay`, and gilrs stops the
        // effect one tick after `Repeat::For`, where it still calculates the level. A delay of
        // two ticks keeps the level 0 in that tick.
        let scheduling = Replay {
            after: Ticks::from_ms(0),
            play_for: time,
            with_delay: Ticks::from_ms(2 * GILRS_TICK_MS),
        };
        let part = |kind| BaseEffect {
            kind,
            scheduling,
            envelope: Envelope::default(),
        };
        Self {
            parts: [
                part(BaseEffectType::Strong {
                    magnitude: magnitude(levels.low()),
                }),
                part(BaseEffectType::Weak {
                    magnitude: magnitude(levels.high()),
                }),
            ],
            repeat: Repeat::For(time),
        }
    }
}

/// A level from 0 to 1 as a gilrs magnitude.
fn magnitude(level: f32) -> u16 {
    (level * f32::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use gilrs::ff::{BaseEffect, BaseEffectType, Envelope, Repeat, Replay, Ticks};

    use super::RumbleEffect;
    use crate::motor_levels::MotorLevels;

    fn part(kind: BaseEffectType, ticks: u32) -> BaseEffect {
        BaseEffect {
            kind,
            scheduling: Replay {
                after: Ticks::from_ms(0),
                play_for: Ticks::from_ms(ticks * 50),
                with_delay: Ticks::from_ms(100),
            },
            envelope: Envelope::default(),
        }
    }

    #[test]
    fn the_effect_has_a_strong_low_part_and_a_weak_high_part_with_a_delay_of_two_ticks() {
        let effect = RumbleEffect::new(MotorLevels::new(1.0, 0.25).unwrap(), 0.2);

        assert_eq!(
            effect,
            RumbleEffect {
                parts: [
                    part(
                        BaseEffectType::Strong {
                            magnitude: u16::MAX
                        },
                        4
                    ),
                    part(BaseEffectType::Weak { magnitude: 16383 }, 4),
                ],
                repeat: Repeat::For(Ticks::from_ms(200)),
            }
        );
    }

    #[test]
    fn the_time_rounds_up_to_the_next_tick() {
        let effect = RumbleEffect::new(MotorLevels::new(0.5, 0.5).unwrap(), 0.12);

        assert_eq!(effect.repeat, Repeat::For(Ticks::from_ms(150)));
        assert_eq!(effect.parts[0].scheduling.play_for, Ticks::from_ms(150));
    }

    #[test]
    fn a_time_under_one_millisecond_plays_for_one_tick() {
        let effect = RumbleEffect::new(MotorLevels::new(0.5, 0.5).unwrap(), 0.0005);

        assert_eq!(effect.repeat, Repeat::For(Ticks::from_ms(50)));
        assert_eq!(effect.parts[1].scheduling.play_for, Ticks::from_ms(50));
    }
}
