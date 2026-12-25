import type { EnvironmentPatch } from './EnvironmentPatch';

export interface EnvironmentService {
  /**
   * Sets the sky, the sky light intensity and rotation, and the turn of the sky in radians. A missing field keeps its
   * value. A bad sky throws at the call and changes nothing.
   */
  set(patch: EnvironmentPatch): void;
}
