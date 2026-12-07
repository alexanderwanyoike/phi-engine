import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Vector3 } from '../math/Vector3';

export class CameraService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set2D(x: number, y: number, halfHeight?: number): void {
    this.bus?.setCamera2D(x, y, halfHeight);
  }

  set3D(position: Vector3, target: Vector3, fovDegrees?: number): void {
    this.bus?.setCamera3D(position.toArray(), target.toArray(), fovDegrees);
  }
}
