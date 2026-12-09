/** Character movement limits. Distances use engine units and angles use radians. */
export interface CharacterBodyOptions {
  floorMaxAngle?: number;
  floorSnapLength?: number;
  safeMargin?: number;
  maxStepHeight?: number;
  minStepWidth?: number;
}
