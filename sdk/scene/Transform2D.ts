import { Vector2 } from '../math/Vector2';
import {
  bindTransformOwner,
  clearTransformDirty,
  markTransform2dDirty,
  packTransform2d,
  readTransformOptions,
  setRawTransform2d,
} from '../runtime/internal';
import {
  checkTransformNumber,
  checkTransformOptions,
  transformCoordinates,
} from '../runtime/transformCoordinates';

interface Transform2DOwner {
  [markTransform2dDirty](): boolean;
}

type Position2D =
  | { position: Readonly<Vector2>; x?: never; y?: never }
  | { position?: never; x?: number; y?: number };
type Scale2D =
  | { scale: Readonly<Vector2>; scaleX?: never; scaleY?: never }
  | { scale?: never; scaleX?: number; scaleY?: number };

export type Transform2DOptions =
  Transform2D | (Position2D & Scale2D & { rotation?: number; z?: number });

export type Transform2DValues = Partial<
  Pick<Transform2D, 'x' | 'y' | 'rotation' | 'scaleX' | 'scaleY' | 'z'>
>;

export function applyTransform2DValues(current: Transform2D, values: Transform2DValues): void {
  Object.assign(current, {
    x: values.x ?? current.x,
    y: values.y ?? current.y,
    rotation: values.rotation ?? current.rotation,
    scaleX: values.scaleX ?? current.scaleX,
    scaleY: values.scaleY ?? current.scaleY,
    z: values.z ?? current.z,
  });
}

export class Transform2D {
  static [readTransformOptions](
    init: Transform2DOptions | undefined,
    call: string,
  ): Transform2DValues {
    if (init === undefined) return {};
    checkTransformOptions(init, call, [
      'position',
      'x',
      'y',
      'rotation',
      'scale',
      'scaleX',
      'scaleY',
      'z',
    ]);
    // The position and scale getters on a Transform instance duplicate its scalar fields.
    const [x, y] = transformCoordinates(
      call,
      'transform2d.position',
      init instanceof Transform2D ? undefined : init.position,
      { 'transform2d.x': init.x, 'transform2d.y': init.y },
    );
    const [scaleX, scaleY] = transformCoordinates(
      call,
      'transform2d.scale',
      init instanceof Transform2D ? undefined : init.scale,
      { 'transform2d.scaleX': init.scaleX, 'transform2d.scaleY': init.scaleY },
    );
    const { rotation, z } = init;
    checkTransformNumber(call, 'transform2d.rotation', rotation);
    checkTransformNumber(call, 'transform2d.z', z);
    return { x, y, scaleX, scaleY, rotation, z };
  }

  #x = 0;

  #y = 0;

  #rotation = 0;

  #scaleX = 1;

  #scaleY = 1;

  #z = 0;

  #owner: Transform2DOwner | null = null;

  #dirty = false;

  constructor(init?: Transform2DOptions) {
    if (init !== undefined) {
      applyTransform2DValues(this, Transform2D[readTransformOptions](init, 'new Transform2D'));
    }
  }

  get x(): number {
    return this.#x;
  }

  set x(value: number) {
    if (value !== this.#x) {
      this.#x = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  get y(): number {
    return this.#y;
  }

  set y(value: number) {
    if (value !== this.#y) {
      this.#y = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  get rotation(): number {
    return this.#rotation;
  }

  set rotation(value: number) {
    if (value !== this.#rotation) {
      this.#rotation = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  get scaleX(): number {
    return this.#scaleX;
  }

  set scaleX(value: number) {
    if (value !== this.#scaleX) {
      this.#scaleX = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  get scaleY(): number {
    return this.#scaleY;
  }

  set scaleY(value: number) {
    if (value !== this.#scaleY) {
      this.#scaleY = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  get z(): number {
    return this.#z;
  }

  set z(value: number) {
    if (value !== this.#z) {
      this.#z = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  [bindTransformOwner](owner: Transform2DOwner | null): void {
    this.#owner = owner;
    this.#dirty = false;
  }

  [clearTransformDirty](): void {
    this.#dirty = false;
  }

  [packTransform2d](
    idsBuf: Float64Array,
    dataBuf: Float32Array,
    count: number,
    id: number,
  ): boolean {
    this.#dirty = false;
    const x = this.#x;
    const y = this.#y;
    const rot = this.#rotation;
    const sx = this.#scaleX;
    const sy = this.#scaleY;
    const z = this.#z;
    if (
      typeof x === 'number' &&
      x - x === 0 &&
      typeof y === 'number' &&
      y - y === 0 &&
      typeof rot === 'number' &&
      rot - rot === 0 &&
      typeof sx === 'number' &&
      sx - sx === 0 &&
      typeof sy === 'number' &&
      sy - sy === 0 &&
      typeof z === 'number' &&
      z - z === 0
    ) {
      const ids = idsBuf;
      const data = dataBuf;
      ids[count] = id;
      const base = count * 6;
      data[base] = x;
      data[base + 1] = y;
      data[base + 2] = rot;
      data[base + 3] = sx;
      data[base + 4] = sy;
      data[base + 5] = z;
      return true;
    }
    return false;
  }

  [setRawTransform2d](
    x: number,
    y: number,
    rotation: number,
    scaleX: number,
    scaleY: number,
    z: number,
  ): void {
    this.#x = x;
    this.#y = y;
    this.#rotation = rotation;
    this.#scaleX = scaleX;
    this.#scaleY = scaleY;
    this.#z = z;
  }

  get position(): Vector2 {
    return new Vector2(this.#x, this.#y);
  }

  set position(v: Vector2) {
    const vx = v.x;
    const vy = v.y;
    if (vx !== this.#x || vy !== this.#y) {
      this.#x = vx;
      this.#y = vy;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  get scale(): Vector2 {
    return new Vector2(this.#scaleX, this.#scaleY);
  }

  set scale(value: Vector2) {
    const x = value?.x;
    const y = value?.y;
    checkTransformNumber('Transform2D.scale', 'x', x, true);
    checkTransformNumber('Transform2D.scale', 'y', y, true);
    if (x !== this.#scaleX || y !== this.#scaleY) {
      this.#scaleX = x;
      this.#scaleY = y;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  translate(dx: number, dy: number): void {
    const nx = this.#x + dx;
    const ny = this.#y + dy;
    if (nx !== this.#x || ny !== this.#y) {
      this.#x = nx;
      this.#y = ny;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }

  setScale(sx: number, sy?: number): void {
    const y = sy ?? sx;
    if (sx !== this.#scaleX || y !== this.#scaleY) {
      this.#scaleX = sx;
      this.#scaleY = y;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform2dDirty]();
      }
    }
  }
}

export function readTransform2D(
  init: Transform2DOptions | undefined,
  call: string,
): Transform2DValues {
  return Transform2D[readTransformOptions](init, call);
}
