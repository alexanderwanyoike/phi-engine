/** Character movement limits. Distances use engine units and angles use radians. */
export interface CharacterBodyOptions {
  floorMaxAngle?: number;
  floorSnapLength?: number;
  safeMargin?: number;
  maxStepHeight?: number;
  minStepWidth?: number;
}

export const characterBodyOptionFields = Object.keys({
  floorMaxAngle: true,
  floorSnapLength: true,
  safeMargin: true,
  maxStepHeight: true,
  minStepWidth: true,
} satisfies Record<keyof CharacterBodyOptions, true>) as (keyof CharacterBodyOptions)[];
