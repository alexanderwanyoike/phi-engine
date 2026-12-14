import type { Vector3 } from '../math/Vector3';

/** A plane in world space. The normal points into the part of the world to draw. */
export interface ClipPlane {
  readonly point: Readonly<Vector3>;
  readonly normal: Readonly<Vector3>;
}
