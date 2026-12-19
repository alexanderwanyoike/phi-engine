import type { SkyMaterial } from './SkyMaterial';

export interface EnvironmentPatch {
  /** `'gradient'` draws the sky colours of the scene. A sky material replaces the whole sky. */
  sky?: 'gradient' | SkyMaterial;
  skyLightIntensity?: number;
  skyLightRotation?: number;
}
