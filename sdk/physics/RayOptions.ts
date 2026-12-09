import type { Entity } from '../scene/Entity';
import type { LayerName } from './LayerName';

export interface RayOptions {
  /** Omit the mask to use all layers. An empty list selects none. */
  mask?: readonly LayerName[];
  exclude?: readonly Entity[];
  includeSensors?: boolean;
}
