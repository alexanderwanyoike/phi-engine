import type { LayerName } from './LayerName';

/** The layer memberships and mask of a collider. */
export interface ColliderLayerOptions {
  /** An empty list selects the first project layer. */
  layers?: readonly LayerName[];
  /** An omitted mask accepts all layers. An empty mask accepts none. */
  mask?: readonly LayerName[] | null;
}
