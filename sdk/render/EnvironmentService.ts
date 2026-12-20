import type { EnvironmentPatch } from './EnvironmentPatch';

export interface EnvironmentService {
  /**
   * Sets the sky and the sky light intensity and rotation in radians. A missing field keeps its
   * value. A bad sky throws at the call and changes nothing.
   */
  set(patch: EnvironmentPatch): void;
}
