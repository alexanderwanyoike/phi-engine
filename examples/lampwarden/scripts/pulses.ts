import type { Pulse } from 'phi-engine/input';

/** The gamepad pulses of the game. */
export const PULSES = {
  /** The low motor gives the push of the Gloom, and the high motor the glass of the lantern. */
  gloomHit: { low: 0.9, high: 0.35, seconds: 0.25 },
  /** The vibration slider plays it, so the player feels the new strength. */
  strengthCheck: { strength: 0.6, seconds: 0.15 },
} as const satisfies Record<string, Pulse>;
