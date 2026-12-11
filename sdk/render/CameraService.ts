import type { Vector3 } from '../math/Vector3';
import type { Camera2DOptions, MainCamera2D } from './MainCamera2D';
import type { Camera3DOptions, MainCamera3D } from './MainCamera3D';

export interface CameraService {
  readonly main2D: MainCamera2D;
  readonly main3D: MainCamera3D;
  set2D(x: number, y: number, options?: Camera2DOptions | number): void;
  set3D(position: Vector3, target: Vector3, options?: Camera3DOptions | number): void;
}
