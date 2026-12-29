/** Fields shared by colliders in both dimensions. */
import type { ColliderLayerOptions } from './ColliderLayerOptions';

export interface ColliderOptions extends ColliderLayerOptions {
  sensor?: boolean;
  friction?: number;
  restitution?: number;
  density?: number;
  /**
   * Calls `onContactEnter()` and `onContactExit()` of both entities. One of the two colliders is
   * enough, and one of the two bodies must be dynamic. It has no effect on a sensor.
   */
  contactEvents?: boolean;
}
