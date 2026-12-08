import type { Vector3 } from '../math/Vector3';

export interface CameraService {
  set2D(x: number, y: number, halfHeight?: number): void;
  set3D(position: Vector3, target: Vector3, fovDegrees?: number): void;
}
