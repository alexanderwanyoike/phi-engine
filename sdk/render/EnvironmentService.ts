import type { SkyLightPatch } from './SkyLightPatch';

export interface EnvironmentService {
  /** Sets the procedural sky light intensity and rotation in radians. */
  set(patch: SkyLightPatch): void;
}
