import { Input, type Pulse, type VibrationStatus } from 'phi-engine/input';

export const PULSES = {
  hit: { strength: 0.5, seconds: 0.15 },
  shieldEmpty: { low: 1, high: 0.6, seconds: 0.45 },
} as const satisfies Record<string, Pulse>;

Input.vibrate(PULSES.hit);
Input.vibrate({ low: 0.9, high: 0.35, seconds: 0.25 });
Input.stopVibration();
export const status: VibrationStatus = Input.vibration;

// @ts-expect-error A pulse has one strength or one level for each motor, not both.
Input.vibrate({ strength: 0.5, low: 1, seconds: 0.2 });
// @ts-expect-error A pulse with levels needs both motors.
Input.vibrate({ low: 1, seconds: 0.2 });
// @ts-expect-error A pulse needs its time.
Input.vibrate({ strength: 0.5 });
// @ts-expect-error The status is read-only.
Input.vibration = 'ready';
// @ts-expect-error The status has only the names of the API.
export const unknownStatus: VibrationStatus = 'rumble';
