import type { Vector3 } from '../math/Vector3';

export type ColliderShape3D =
  | { kind: 'box'; halfExtents: Vector3 }
  | { kind: 'sphere'; radius: number }
  | { kind: 'capsule'; radius: number; height: number }
  | { kind: 'cylinder'; radius: number; height: number };
