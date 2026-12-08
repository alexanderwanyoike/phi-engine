/** Fields shared by colliders in both dimensions. */
import type { ColliderLayerOptions } from './ColliderLayerOptions';

export interface ColliderOptions extends ColliderLayerOptions {
  sensor?: boolean;
  friction?: number;
  restitution?: number;
  density?: number;
  contactEvents?: boolean;
}
