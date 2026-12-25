import type { SkyLightFile } from './SkyLightFile';
import type { SkyMaterial } from './SkyMaterial';

export interface EnvironmentPatch {
  /** `'gradient'` draws the sky colours of the scene. A sky material replaces the whole sky. */
  sky?: 'gradient' | SkyMaterial;
  skyLightIntensity?: number;
  skyLightRotation?: number;
  /**
   * The turn of the sky and its light about world Y, in radians. A positive turn is
   * counter-clockwise seen from above. A change of the turn draws the light of a sky material
   * again.
   */
  skyTurn?: number;
  /** The cubes of the sky light in place of the cubes of the sky. `null` removes the file. */
  skyLightFile?: SkyLightFile | null;
}
