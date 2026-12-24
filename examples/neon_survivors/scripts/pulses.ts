import type { Pulse } from 'phi-engine/input';

/** The gamepad pulses of the game. */
export const PULSES = {
  hit: { strength: 0.5, seconds: 0.15 },
  shieldEmpty: { low: 1, high: 0.6, seconds: 0.45 },
  /** The vibration slider plays it, so the player feels the new strength. */
  strengthCheck: { strength: 0.6, seconds: 0.15 },
} as const satisfies Record<string, Pulse>;
