import type { Vector3 } from '../math/Vector3';

/** Where the particles start. The scale of the entity scales the shape. */
export type EmissionShape =
  | { readonly kind: 'point' }
  | { readonly kind: 'sphere'; readonly radius: number }
  | { readonly kind: 'sphere_surface'; readonly radius: number }
  | { readonly kind: 'box'; readonly extents: Vector3 }
  | { readonly kind: 'ring'; readonly radius: number; readonly thickness: number };
