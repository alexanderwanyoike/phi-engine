import type { SkyMaterialPath } from '../assets/MaterialPath';
import type { MaterialParams } from './MaterialParams';

/** A sky material file and values for its parameters. */
export interface SkyMaterial {
  material: SkyMaterialPath;
  params?: MaterialParams;
}
