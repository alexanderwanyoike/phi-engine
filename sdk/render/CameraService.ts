import type { Vector3 } from '../math/Vector3';
import type { MainCamera2D } from './MainCamera2D';
import type { Camera2DOptions } from './Camera2DOptions';
import type { MainCamera3D } from './MainCamera3D';
import type { Camera3DOptions } from './Camera3DOptions';

export interface CameraService {
  readonly main2D: MainCamera2D;
  readonly main3D: MainCamera3D;
  set2D(x: number, y: number, options?: Camera2DOptions | number): void;
  set3D(position: Vector3, target: Vector3, options?: Camera3DOptions | number): void;
}
