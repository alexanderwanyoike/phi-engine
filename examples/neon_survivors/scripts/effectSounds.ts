import type { SoundPath } from 'phi-engine/assets';

/**
 * The effect sounds of the game. The game preloads them, so that the first play of each effect
 * starts at once.
 */
export const EFFECT_SOUNDS = {
  dash: 'assets/sounds/dash.wav',
  explosion: 'assets/sounds/explosion.wav',
  hit: 'assets/sounds/hit.wav',
  levelUp: 'assets/sounds/level_up.wav',
  pickup: 'assets/sounds/pickup.wav',
  shoot: 'assets/sounds/shoot.wav',
} as const satisfies Record<string, SoundPath>;
