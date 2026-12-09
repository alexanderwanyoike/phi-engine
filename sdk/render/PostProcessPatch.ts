import type { Tonemap } from './Tonemap';

export interface PostProcessPatch {
  bloomIntensity?: number;
  saturation?: number;
  exposure?: number;
  tonemap?: Tonemap;
  vignette?: number;
}
