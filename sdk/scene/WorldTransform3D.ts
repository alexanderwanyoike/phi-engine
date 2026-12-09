import type { Quaternion } from '../math/Quaternion';
import type { Vector3 } from '../math/Vector3';

export interface WorldTransform3D {
  readonly position: Readonly<Vector3>;
  readonly rotation: Quaternion;
  readonly scale: Readonly<Vector3>;
}
