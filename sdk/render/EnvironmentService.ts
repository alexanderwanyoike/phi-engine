import type { EnvironmentPatch } from './EnvironmentPatch';

export interface EnvironmentService {
  /** Sets the procedural sky light intensity and rotation in radians. */
  set(patch: EnvironmentPatch): void;
}
