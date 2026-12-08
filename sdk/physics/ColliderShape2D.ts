import type { Vector2 } from '../math/Vector2';

export type ColliderShape2D =
  | { kind: 'rectangle'; halfExtents: Vector2 }
  | { kind: 'circle'; radius: number }
  | { kind: 'capsule'; radius: number; height: number }
  | { kind: 'polygon'; points: Vector2[] };
