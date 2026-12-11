import { Vector2 } from '../math/Vector2';
import {
  markChanged,
  readTransformOptions,
  setTransformOwner,
  transformOwner,
} from '../runtime/internal';
import type { TransformOwner } from '../runtime/TransformOwner';
import {
  checkTransformNumber,
  checkTransformOptions,
  transformCoordinates,
} from '../runtime/transformCoordinates';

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

  // An own property would be copied by Object.assign and spread, so the owner is private.
  #owner: TransformOwner | null = null;

  /** The entity that this transform belongs to, or null. */
  get [transformOwner](): TransformOwner | null {
    return this.#owner;
  }

  [setTransformOwner](owner: TransformOwner | null): void {
    this.#owner = owner;
  }

  #x = 0;

  #y = 0;

  #rotation = 0;

  #scaleX = 1;

  #scaleY = 1;

  #z = 0;

  get x(): number {
    return this.#x;
  }

  set x(value: number) {
    if (value !== this.#x) this.#owner?.[markChanged]();
    this.#x = value;
  }

  get y(): number {
    return this.#y;
  }

  set y(value: number) {
    if (value !== this.#y) this.#owner?.[markChanged]();
    this.#y = value;
  }

  get rotation(): number {
    return this.#rotation;
  }

  set rotation(value: number) {
    if (value !== this.#rotation) this.#owner?.[markChanged]();
    this.#rotation = value;
  }

  get scaleX(): number {
    return this.#scaleX;
  }

  set scaleX(value: number) {
    if (value !== this.#scaleX) this.#owner?.[markChanged]();
    this.#scaleX = value;
  }

  get scaleY(): number {
    return this.#scaleY;
  }

  set scaleY(value: number) {
    if (value !== this.#scaleY) this.#owner?.[markChanged]();
    this.#scaleY = value;
  }

  get z(): number {
    return this.#z;
  }

  set z(value: number) {
    if (value !== this.#z) this.#owner?.[markChanged]();
    this.#z = value;
  }

  constructor(init?: Transform2DOptions) {
    applyTransform2DValues(this, Transform2D[readTransformOptions](init, 'new Transform2D'));
  }

  get position(): Vector2 {
    return new Vector2(this.x, this.y);
  }

  set position(v: Vector2) {
    this.x = v.x;
    this.y = v.y;
  }

  get scale(): Vector2 {
    return new Vector2(this.scaleX, this.scaleY);
  }

  set scale(value: Vector2) {
    const x = value?.x;
    const y = value?.y;
    checkTransformNumber('Transform2D.scale', 'x', x, true);
    checkTransformNumber('Transform2D.scale', 'y', y, true);
    this.scaleX = x;
    this.scaleY = y;
  }

  translate(dx: number, dy: number): void {
    this.x += dx;
    this.y += dy;
  }

  setScale(sx: number, sy?: number): void {
    this.scaleX = sx;
    this.scaleY = sy ?? sx;
  }
}

export function readTransform2D(
  init: Transform2DOptions | undefined,
  call: string,
): Transform2DValues {
  return Transform2D[readTransformOptions](init, call);
}
