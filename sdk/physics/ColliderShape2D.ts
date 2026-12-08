import type { Vector2 } from '../math/Vector2';

export type ColliderShape2D =
  | { readonly kind: 'rectangle'; readonly halfExtents: Readonly<Vector2> }
  | { readonly kind: 'circle'; readonly radius: number }
  | { readonly kind: 'capsule'; readonly radius: number; readonly height: number }
  | { readonly kind: 'polygon'; readonly points: readonly Readonly<Vector2>[] };
