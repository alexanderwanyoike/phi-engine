import { Vector2 } from '../math/Vector2';
import { Vector3 } from '../math/Vector3';
import { cameraLayers, cameraNumber, cameraVector } from '../render/CameraValues';
import type { CameraService } from '../render/CameraService';
import type { MainCamera2D } from '../render/MainCamera2D';
import type { Camera2DOptions } from '../render/Camera2DOptions';
import type { MainCamera3D } from '../render/MainCamera3D';
import type { Camera3DOptions } from '../render/Camera3DOptions';
import type { EngineOutputBus } from './EngineOutputBus';
import { main2DFromWire, main3DFromWire, type MainViewsWire } from './MainViewsWire';

function engineVector(vector: Vector3): Readonly<Vector3> {
  return Object.freeze(
    new Vector3(Math.fround(vector.x), Math.fround(vector.y), Math.fround(vector.z)),
  );
}

function checkOptions(
  property: string,
  value: unknown,
  lensKey: 'halfHeight' | 'fovDegrees',
): void {
  if (value === undefined || typeof value === 'number') return;
  if (
    value === null ||
    typeof value !== 'object' ||
    Object.prototype.toString.call(value) !== '[object Object]' ||
    Object.keys(value).some((key) => key !== lensKey && key !== 'layers')
  ) {
    throw new Error(
      `${property} needs a number or options, such as { layers: ['default'] }. It got ${JSON.stringify(value)}.`,
    );
  }
}

export class RuntimeCamera implements CameraService {
  private bus: EngineOutputBus | null = null;

  private limits: MainViewsWire['limits'] | null = null;

  private get lensLimits(): MainViewsWire['limits'] {
    if (!this.limits) throw new Error('Set the camera during a game step, such as in onStart().');
    return this.limits;
  }

  private two: MainCamera2D | null = null;

  private three: MainCamera3D | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  sync(views: MainViewsWire): void {
    this.limits = views.limits;
    this.two = main2DFromWire(views.camera2d);
    this.three = main3DFromWire(views.camera3d);
  }

  get main2D(): MainCamera2D {
    if (!this.two) throw new Error('Read Camera.main2D during a game step, such as in onStart().');
    return this.two;
  }

  get main3D(): MainCamera3D {
    if (!this.three)
      throw new Error('Read Camera.main3D during a game step, such as in onStart().');
    return this.three;
  }

  set2D(x: number, y: number, options?: Camera2DOptions | number): void {
    checkOptions('Camera.set2D', options, 'halfHeight');
    cameraNumber('Camera.set2D x', x, 0);
    cameraNumber('Camera.set2D y', y, 0);
    const settings = typeof options === 'number' ? { halfHeight: options } : (options ?? {});
    const { halfHeight } = settings;
    if (halfHeight !== undefined) {
      const { min_half_height: min } = this.lensLimits;
      if (
        !Number.isFinite(halfHeight) ||
        !Number.isFinite(Math.fround(halfHeight)) ||
        halfHeight < min
      ) {
        throw new RangeError(
          `Camera.set2D halfHeight needs a finite value of at least ${min}, such as 12. It got ${halfHeight}.`,
        );
      }
    }
    const layers =
      settings.layers === undefined
        ? undefined
        : cameraLayers('Camera.set2D layers', settings.layers);
    this.bus?.setCamera2D(x, y, halfHeight, layers);
    if (this.two) {
      this.two = Object.freeze({
        ...this.two,
        position: Object.freeze(new Vector2(Math.fround(x), Math.fround(y))),
        halfHeight: halfHeight === undefined ? this.two.halfHeight : Math.fround(halfHeight),
        layers: layers ?? this.two.layers,
      });
    }
  }

  set3D(position: Vector3, target: Vector3, options?: Camera3DOptions | number): void {
    checkOptions('Camera.set3D', options, 'fovDegrees');
    cameraVector('Camera.set3D position', position);
    cameraVector('Camera.set3D target', target);
    const settings = typeof options === 'number' ? { fovDegrees: options } : (options ?? {});
    const { fovDegrees } = settings;
    if (fovDegrees !== undefined) {
      const { min_fov: min, max_fov: max } = this.lensLimits;
      if (!Number.isFinite(fovDegrees) || fovDegrees < min || fovDegrees > max) {
        throw new RangeError(
          `Camera.set3D fovDegrees needs an angle from ${min} to ${max}, such as 50. It got ${fovDegrees}.`,
        );
      }
    }
    const layers =
      settings.layers === undefined
        ? undefined
        : cameraLayers('Camera.set3D layers', settings.layers);
    this.bus?.setCamera3D(position.toArray(), target.toArray(), fovDegrees, layers);
    if (this.three) {
      this.three = Object.freeze({
        ...this.three,
        position: engineVector(position),
        target: engineVector(target),
        fovDegrees: fovDegrees === undefined ? this.three.fovDegrees : Math.fround(fovDegrees),
        layers: layers ?? this.three.layers,
      });
    }
  }
}

export const runtimeCamera = new RuntimeCamera();
