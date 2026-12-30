import { Euler } from '../math/Euler';
import { normalizedQuaternionValues, Quaternion, requireFiniteVector } from '../math/Quaternion';
import { Vector3 } from '../math/Vector3';
import {
  markChanged,
  physicsRotation,
  readOnDemand,
  readTransformOptions,
  setTransformOwner,
  transformOwner,
} from '../runtime/internal';
import type { TransformOwner } from '../runtime/TransformOwner';
import {
  checkTransformNumber,
  checkTransformOptions,
  describeTransformValue,
  transformCoordinates,
} from '../runtime/transformCoordinates';

type Position3D =
  | { position: Readonly<Vector3>; x?: never; y?: never; z?: never }
  | { position?: never; x?: number; y?: number; z?: number };
type Scale3D =
  | { scale: Readonly<Vector3>; scaleX?: never; scaleY?: never; scaleZ?: never }
  | { scale?: never; scaleX?: number; scaleY?: number; scaleZ?: number };

export type Transform3DOptions = Transform3D | (Position3D & Scale3D & { rotation?: Quaternion });

export type Transform3DValues = Partial<
  Pick<Transform3D, 'x' | 'y' | 'z' | 'rotation' | 'scaleX' | 'scaleY' | 'scaleZ'>
>;

export function applyTransform3DValues(current: Transform3D, values: Transform3DValues): void {
  Object.assign(current, {
    x: values.x ?? current.x,
    y: values.y ?? current.y,
    z: values.z ?? current.z,
    scaleX: values.scaleX ?? current.scaleX,
    scaleY: values.scaleY ?? current.scaleY,
    scaleZ: values.scaleZ ?? current.scaleZ,
    ...(values.rotation === undefined ? {} : { rotation: values.rotation }),
  });
}

function checkedRotation(value: Quaternion | undefined, call: string): Quaternion | undefined {
  if (value === undefined) return undefined;
  const field = `${call} transform3d.rotation`;
  if (value === null || typeof value !== 'object' || Array.isArray(value)) {
    throw new RangeError(
      `${field} needs a quaternion, such as Quaternion.Identity. It got ${describeTransformValue(value)}.`,
    );
  }
  const { x, y, z, w } = value;
  if (![x, y, z, w].every(Number.isFinite)) {
    const received = [x, y, z, w].map(describeTransformValue).join(', ');
    throw new RangeError(
      `${field} needs a finite quaternion, such as Quaternion.Identity. It got (${received}).`,
    );
  }
  normalizedQuaternionValues({ x, y, z, w }, field);
  return new Quaternion(x, y, z, w);
}

export class Transform3D {
  static [readTransformOptions](
    init: Transform3DOptions | undefined,
    call: string,
  ): Transform3DValues {
    if (init === undefined) return {};
    checkTransformOptions(init, call, [
      'position',
      'x',
      'y',
      'z',
      'rotation',
      'scale',
      'scaleX',
      'scaleY',
      'scaleZ',
    ]);
    // The position and scale getters on a Transform instance duplicate its scalar fields.
    const [x, y, z] = transformCoordinates(
      call,
      'transform3d.position',
      init instanceof Transform3D ? undefined : init.position,
      { 'transform3d.x': init.x, 'transform3d.y': init.y, 'transform3d.z': init.z },
    );
    const [scaleX, scaleY, scaleZ] = transformCoordinates(
      call,
      'transform3d.scale',
      init instanceof Transform3D ? undefined : init.scale,
      {
        'transform3d.scaleX': init.scaleX,
        'transform3d.scaleY': init.scaleY,
        'transform3d.scaleZ': init.scaleZ,
      },
    );
    const rotation = checkedRotation(init.rotation, call);
    return { x, y, z, scaleX, scaleY, scaleZ, rotation };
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

  #z = 0;

  #scaleX = 1;

  #scaleY = 1;

  #scaleZ = 1;

  #rotation = Quaternion.Identity;

  get x(): number {
    this.#owner?.[readOnDemand]();
    return this.#x;
  }

  set x(value: number) {
    this.#owner?.[readOnDemand]();
    if (value !== this.#x) this.#owner?.[markChanged]();
    this.#x = value;
  }

  get y(): number {
    this.#owner?.[readOnDemand]();
    return this.#y;
  }

  set y(value: number) {
    this.#owner?.[readOnDemand]();
    if (value !== this.#y) this.#owner?.[markChanged]();
    this.#y = value;
  }

  get z(): number {
    this.#owner?.[readOnDemand]();
    return this.#z;
  }

  set z(value: number) {
    this.#owner?.[readOnDemand]();
    if (value !== this.#z) this.#owner?.[markChanged]();
    this.#z = value;
  }

  get scaleX(): number {
    this.#owner?.[readOnDemand]();
    return this.#scaleX;
  }

  set scaleX(value: number) {
    this.#owner?.[readOnDemand]();
    if (value !== this.#scaleX) this.#owner?.[markChanged]();
    this.#scaleX = value;
  }

  get scaleY(): number {
    this.#owner?.[readOnDemand]();
    return this.#scaleY;
  }

  set scaleY(value: number) {
    this.#owner?.[readOnDemand]();
    if (value !== this.#scaleY) this.#owner?.[markChanged]();
    this.#scaleY = value;
  }

  get scaleZ(): number {
    this.#owner?.[readOnDemand]();
    return this.#scaleZ;
  }

  set scaleZ(value: number) {
    this.#owner?.[readOnDemand]();
    if (value !== this.#scaleZ) this.#owner?.[markChanged]();
    this.#scaleZ = value;
  }

  constructor(init?: Transform3DOptions) {
    this.rotation = Quaternion.Identity;
    applyTransform3DValues(this, Transform3D[readTransformOptions](init, 'new Transform3D'));
  }

  /** The rotation of the entity, with a length of 1. Set a new quaternion to turn it. */
  get rotation(): Quaternion {
    this.#owner?.[readOnDemand]();
    return this.#rotation;
  }

  /** Keeps the normalized rotation, which is the rotation that Rust gets. */
  set rotation(rotation: Quaternion) {
    this.#setRotation(
      new Quaternion(...normalizedQuaternionValues(rotation, 'Transform3D.rotation')),
    );
  }

  /** The physics engine already normalized this f32 quaternion. Keep its exact values. */
  [physicsRotation](rotation: Quaternion): void {
    this.#setRotation(rotation);
  }

  #setRotation(rotation: Quaternion): void {
    this.#owner?.[readOnDemand]();
    const old = this.#rotation;
    if (
      rotation.x !== old.x ||
      rotation.y !== old.y ||
      rotation.z !== old.z ||
      rotation.w !== old.w
    )
      this.#owner?.[markChanged]();
    this.#rotation = rotation;
  }

  get position(): Vector3 {
    return new Vector3(this.x, this.y, this.z);
  }

  set position(v: Vector3) {
    this.x = v.x;
    this.y = v.y;
    this.z = v.z;
  }

  get scale(): Vector3 {
    return new Vector3(this.scaleX, this.scaleY, this.scaleZ);
  }

  set scale(value: Vector3) {
    const x = value?.x;
    const y = value?.y;
    const z = value?.z;
    checkTransformNumber('Transform3D.scale', 'x', x, true);
    checkTransformNumber('Transform3D.scale', 'y', y, true);
    checkTransformNumber('Transform3D.scale', 'z', z, true);
    this.scaleX = x;
    this.scaleY = y;
    this.scaleZ = z;
  }

  translate(dx: number, dy: number, dz: number): void {
    this.x += dx;
    this.y += dy;
    this.z += dz;
  }

  /** The angles of the rotation in the default order of `Euler` (yaw, then pitch, then roll). */
  euler(): Euler {
    return Euler.fromQuaternion(this.rotation);
  }

  setEuler(euler: Euler): void {
    this.rotation = Quaternion.fromEuler(euler);
  }

  /** Turns `angle` radians around the world Y axis, as Bevy's `Transform::rotate_y`. */
  rotateY(angle: number): void {
    if (!Number.isFinite(angle)) {
      throw new RangeError(
        `Transform3D.rotateY needs a finite angle in radians, such as Math.PI / 2. It got ${angle}.`,
      );
    }
    this.rotation = Quaternion.fromAxisAngle(Vector3.Up, angle).multiply(this.rotation);
  }

  /** Turns -Z to `target`, with the top of the entity to `up`. See `Quaternion.lookRotation()`. */
  lookAt(target: Vector3, up: Vector3 = Vector3.Up): void {
    const direction = target.sub(this.position);
    requireFiniteVector(direction, 'Transform3D.lookAt needs a finite direction', 'Vector3.Zero');
    requireFiniteVector(up, 'Transform3D.lookAt needs a finite up vector', 'Vector3.Up');
    this.rotation = Quaternion.lookRotation(direction, up);
  }

  setScale(sx: number, sy?: number, sz?: number): void {
    this.scaleX = sx;
    this.scaleY = sy ?? sx;
    this.scaleZ = sz ?? sx;
  }
}

export function readTransform3D(
  init: Transform3DOptions | undefined,
  call: string,
): Transform3DValues {
  return Transform3D[readTransformOptions](init, call);
}
