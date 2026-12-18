import type { CameraClear } from './CameraClear';
import { cameraColor, cameraFov, cameraVector, positiveCameraNumber } from './CameraValues';
import type { ClipPlane } from './ClipPlane';
import type { RenderTextureName } from './RenderTextureName';
import { TextureCameraState } from './TextureCameraState';
import type { TextureCamera3DOptions } from './TextureCamera3DOptions';
import type { ViewLayerSelection } from './ViewLayerSelection';
import { checkOptions } from '../runtime/checkOptions';

function checkNear(near: number, far: number): number {
  positiveCameraNumber('TextureCamera3D.near', near, 0.1);
  if (Math.fround(near) >= Math.fround(far)) {
    throw new RangeError(
      `TextureCamera3D.near needs a distance below far, such as ${far / 2}. It got ${near}.`,
    );
  }
  return near;
}

function checkFar(far: number, near: number): number {
  positiveCameraNumber('TextureCamera3D.far', far, 200);
  if (Math.fround(far) <= Math.fround(near)) {
    throw new RangeError(
      `TextureCamera3D.far needs a distance above near, such as ${near * 2}. It got ${far}.`,
    );
  }
  return far;
}

function checkClear(value: CameraClear): CameraClear {
  return value === 'sky' ? value : cameraColor('TextureCamera3D.clear', value);
}

function checkPlane(plane: ClipPlane | null): ClipPlane | null {
  if (plane === null) return null;
  if (typeof plane !== 'object' || Array.isArray(plane)) {
    throw new Error(
      `TextureCamera3D.clipPlane needs a plane or null, such as { point: Vector3.Zero, normal: new Vector3(0, 0, -1) }. It got ${JSON.stringify(plane)}.`,
    );
  }
  const point = cameraVector('TextureCamera3D.clipPlane.point', plane.point);
  const normal = cameraVector('TextureCamera3D.clipPlane.normal', plane.normal);
  if (normal.toArray().every((value) => Math.fround(value) === 0)) {
    throw new RangeError(
      `TextureCamera3D.clipPlane.normal needs a nonzero vector, such as new Vector3(0, 0, -1). It got (${normal.x}, ${normal.y}, ${normal.z}).`,
    );
  }
  return Object.freeze({ point: Object.freeze(point), normal: Object.freeze(normal) });
}

const OptionFields = Object.keys({
  target: true,
  order: true,
  active: true,
  layers: true,
  fovDegrees: true,
  near: true,
  far: true,
  clear: true,
  clipPlane: true,
} satisfies Record<keyof TextureCamera3DOptions, true>);

/** Draws a 3D view down the entity's local -Z axis into a render texture. */
export class TextureCamera3D {
  declare private readonly engineDataBrand: void;

  private readonly state: TextureCameraState;

  private fov: number;

  private nearDistance: number;

  private farDistance: number;

  private clearValue: CameraClear;

  private plane: ClipPlane | null;

  constructor(init: TextureCamera3DOptions) {
    checkOptions('TextureCamera3D', init, OptionFields, "{ target: 'minimap' }");
    this.state = new TextureCameraState('TextureCamera3D', init);
    this.fov = cameraFov(
      'TextureCamera3D.fovDegrees',
      init.fovDegrees === undefined ? 50 : init.fovDegrees,
    );
    const { near = 0.1, far = 200 } = init;
    this.nearDistance =
      init.far === undefined
        ? checkNear(near, far)
        : positiveCameraNumber('TextureCamera3D.near', near, 0.1);
    this.farDistance = checkFar(far, this.nearDistance);
    this.clearValue = checkClear(init.clear === undefined ? 'sky' : init.clear);
    this.plane = checkPlane(init.clipPlane ?? null);
  }

  get target(): RenderTextureName {
    return this.state.target;
  }

  set target(value: RenderTextureName) {
    this.state.target = value;
  }

  get order(): number {
    return this.state.order;
  }

  set order(value: number) {
    this.state.order = value;
  }

  get active(): boolean {
    return this.state.active;
  }

  set active(value: boolean) {
    this.state.active = value;
  }

  get layers(): ViewLayerSelection {
    return this.state.layers;
  }

  set layers(value: ViewLayerSelection) {
    this.state.layers = value;
  }

  get fovDegrees(): number {
    return this.fov;
  }

  set fovDegrees(value: number) {
    this.fov = cameraFov('TextureCamera3D.fovDegrees', value);
  }

  get near(): number {
    return this.nearDistance;
  }

  set near(value: number) {
    this.nearDistance = checkNear(value, this.farDistance);
  }

  get far(): number {
    return this.farDistance;
  }

  set far(value: number) {
    this.farDistance = checkFar(value, this.nearDistance);
  }

  get clear(): CameraClear {
    return this.clearValue;
  }

  set clear(value: CameraClear) {
    this.clearValue = checkClear(value);
  }

  get clipPlane(): ClipPlane | null {
    return this.plane;
  }

  set clipPlane(value: ClipPlane | null) {
    this.plane = checkPlane(value);
  }
}
