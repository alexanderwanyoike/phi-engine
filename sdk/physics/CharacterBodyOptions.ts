/** How `moveAndSlide` moves a character. A floating character has walls only. */
export type MotionMode = 'grounded' | 'floating';

/** Character movement limits. Distances use engine units and angles use radians. */
export interface CharacterBodyOptions {
  motionMode?: MotionMode;
  floorMaxAngle?: number;
  floorSnapLength?: number;
  safeMargin?: number;
  maxStepHeight?: number;
  minStepWidth?: number;
}

export const characterBodyOptionFields = Object.keys({
  motionMode: true,
  floorMaxAngle: true,
  floorSnapLength: true,
  safeMargin: true,
  maxStepHeight: true,
  minStepWidth: true,
} satisfies Record<keyof CharacterBodyOptions, true>) as (keyof CharacterBodyOptions)[];
