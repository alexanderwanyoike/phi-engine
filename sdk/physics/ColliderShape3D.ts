import type { Vector3 } from '../math/Vector3';

export type ColliderShape3D =
  | { readonly kind: 'box'; readonly halfExtents: Readonly<Vector3> }
  | { readonly kind: 'sphere'; readonly radius: number }
  | { readonly kind: 'capsule'; readonly radius: number; readonly height: number }
  | { readonly kind: 'cylinder'; readonly radius: number; readonly height: number };
