import { Euler } from '../math/Euler';
import { normalizedQuaternionValues, Quaternion, requireFiniteVector } from '../math/Quaternion';
import { Vector3 } from '../math/Vector3';
import {
  bindTransformOwner,
  clearTransformDirty,
  markTransform3dDirty,
  packTransform3d,
  physicsRotation,
  readTransformOptions,
  setRawTransform3d,
} from '../runtime/internal';
import {
  checkTransformNumber,
  checkTransformOptions,
  describeTransformValue,
  transformCoordinates,
} from '../runtime/transformCoordinates';

interface Transform3DOwner {
  [markTransform3dDirty](): boolean;
}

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

  #x = 0;

  #y = 0;

  #z = 0;

  #scaleX = 1;

  #scaleY = 1;

  #scaleZ = 1;

  #rotation = Quaternion.Identity;

  #owner: Transform3DOwner | null = null;

  #dirty = false;

  constructor(init?: Transform3DOptions) {
    if (init !== undefined) {
      applyTransform3DValues(this, Transform3D[readTransformOptions](init, 'new Transform3D'));
    }
  }

  get x(): number {
    return this.#x;
  }

  set x(value: number) {
    if (value !== this.#x) {
      this.#x = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform3dDirty]();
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
        this.#dirty = this.#owner[markTransform3dDirty]();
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
        this.#dirty = this.#owner[markTransform3dDirty]();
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
        this.#dirty = this.#owner[markTransform3dDirty]();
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
        this.#dirty = this.#owner[markTransform3dDirty]();
      }
    }
  }

  get scaleZ(): number {
    return this.#scaleZ;
  }

  set scaleZ(value: number) {
    if (value !== this.#scaleZ) {
      this.#scaleZ = value;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform3dDirty]();
      }
    }
  }

  /** The rotation of the entity, with a length of 1. Set a new quaternion to turn it. */
  get rotation(): Quaternion {
    return this.#rotation;
  }

  /** Keeps the normalized rotation, which is the rotation that Rust gets. */
  set rotation(rotation: Quaternion) {
    const rx = rotation.x;
    const ry = rotation.y;
    const rz = rotation.z;
    const rw = rotation.w;
    const largest = Math.max(Math.abs(rx), Math.abs(ry), Math.abs(rz), Math.abs(rw));
    if (!Number.isFinite(largest) || largest === 0) {
      const required = largest === 0 ? 'a quaternion with a length' : 'a finite quaternion';
      throw new RangeError(
        `Transform3D.rotation needs ${required}, such as Quaternion.Identity. It got (${rx}, ${ry}, ${rz}, ${rw}).`,
      );
    }
    const sx = rx / largest;
    const sy = ry / largest;
    const sz = rz / largest;
    const sw = rw / largest;
    const length = Math.sqrt(sx * sx + sy * sy + sz * sz + sw * sw);
    const x = sx / length;
    const y = sy / length;
    const z = sz / length;
    const w = sw / length;
    const prev = this.#rotation;
    if (prev.x === x && prev.y === y && prev.z === z && prev.w === w) return;
    this.#rotation =
      rotation instanceof Quaternion && rx === x && ry === y && rz === z && rw === w
        ? rotation
        : new Quaternion(x, y, z, w);
    if (!this.#dirty && this.#owner !== null) {
      this.#dirty = this.#owner[markTransform3dDirty]();
    }
  }

  /** The physics engine already normalized this f32 quaternion. Keep its exact values. */
  [physicsRotation](rotation: Quaternion): void {
    this.#rotation = rotation;
  }

  [bindTransformOwner](owner: Transform3DOwner | null): void {
    this.#owner = owner;
    this.#dirty = false;
  }

  [clearTransformDirty](): void {
    this.#dirty = false;
  }

  [packTransform3d](
    idsBuf: Float64Array,
    dataBuf: Float32Array,
    count: number,
    id: number,
    syncTarget: { syncedX: number; syncedY: number; syncedZ: number },
  ): boolean {
    this.#dirty = false;
    const x = this.#x;
    const y = this.#y;
    const z = this.#z;
    const sx = this.#scaleX;
    const sy = this.#scaleY;
    const sz = this.#scaleZ;
    if (
      typeof x === 'number' &&
      x - x === 0 &&
      typeof y === 'number' &&
      y - y === 0 &&
      typeof z === 'number' &&
      z - z === 0 &&
      typeof sx === 'number' &&
      sx - sx === 0 &&
      typeof sy === 'number' &&
      sy - sy === 0 &&
      typeof sz === 'number' &&
      sz - sz === 0
    ) {
      const r = this.#rotation;
      const ids = idsBuf;
      const data = dataBuf;
      const target = syncTarget;
      ids[count] = id;
      const base = count * 10;
      data[base] = x;
      data[base + 1] = y;
      data[base + 2] = z;
      data[base + 3] = r.x;
      data[base + 4] = r.y;
      data[base + 5] = r.z;
      data[base + 6] = r.w;
      data[base + 7] = sx;
      data[base + 8] = sy;
      data[base + 9] = sz;
      target.syncedX = x;
      target.syncedY = y;
      target.syncedZ = z;
      return true;
    }
    return false;
  }

  [setRawTransform3d](
    x: number,
    y: number,
    z: number,
    rotation: Quaternion,
    scaleX?: number,
    scaleY?: number,
    scaleZ?: number,
  ): void {
    this.#x = x;
    this.#y = y;
    this.#z = z;
    this.#rotation = rotation;
    if (scaleX !== undefined) this.#scaleX = scaleX;
    if (scaleY !== undefined) this.#scaleY = scaleY;
    if (scaleZ !== undefined) this.#scaleZ = scaleZ;
  }

  get position(): Vector3 {
    return new Vector3(this.#x, this.#y, this.#z);
  }

  set position(v: Vector3) {
    const vx = v.x;
    const vy = v.y;
    const vz = v.z;
    if (vx !== this.#x || vy !== this.#y || vz !== this.#z) {
      this.#x = vx;
      this.#y = vy;
      this.#z = vz;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform3dDirty]();
      }
    }
  }

  get scale(): Vector3 {
    return new Vector3(this.#scaleX, this.#scaleY, this.#scaleZ);
  }

  set scale(value: Vector3) {
    const x = value?.x;
    const y = value?.y;
    const z = value?.z;
    checkTransformNumber('Transform3D.scale', 'x', x, true);
    checkTransformNumber('Transform3D.scale', 'y', y, true);
    checkTransformNumber('Transform3D.scale', 'z', z, true);
    if (x !== this.#scaleX || y !== this.#scaleY || z !== this.#scaleZ) {
      this.#scaleX = x;
      this.#scaleY = y;
      this.#scaleZ = z;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform3dDirty]();
      }
    }
  }

  translate(dx: number, dy: number, dz: number): void {
    const nx = this.#x + dx;
    const ny = this.#y + dy;
    const nz = this.#z + dz;
    if (nx !== this.#x || ny !== this.#y || nz !== this.#z) {
      this.#x = nx;
      this.#y = ny;
      this.#z = nz;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform3dDirty]();
      }
    }
  }

  /** The angles of the rotation in the default order of `Euler` (yaw, then pitch, then roll). */
  euler(): Euler {
    return Euler.fromQuaternion(this.#rotation);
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
    this.rotation = Quaternion.fromAxisAngle(Vector3.Up, angle).multiply(this.#rotation);
  }

  /** Turns -Z to `target`, with the top of the entity to `up`. See `Quaternion.lookRotation()`. */
  lookAt(target: Vector3, up: Vector3 = Vector3.Up): void {
    const direction = target.sub(this.position);
    requireFiniteVector(direction, 'Transform3D.lookAt needs a finite direction', 'Vector3.Zero');
    requireFiniteVector(up, 'Transform3D.lookAt needs a finite up vector', 'Vector3.Up');
    this.rotation = Quaternion.lookRotation(direction, up);
  }

  setScale(sx: number, sy?: number, sz?: number): void {
    const y = sy ?? sx;
    const z = sz ?? sx;
    if (sx !== this.#scaleX || y !== this.#scaleY || z !== this.#scaleZ) {
      this.#scaleX = sx;
      this.#scaleY = y;
      this.#scaleZ = z;
      if (!this.#dirty && this.#owner !== null) {
        this.#dirty = this.#owner[markTransform3dDirty]();
      }
    }
  }
}

export function readTransform3D(
  init: Transform3DOptions | undefined,
  call: string,
): Transform3DValues {
  return Transform3D[readTransformOptions](init, call);
}
