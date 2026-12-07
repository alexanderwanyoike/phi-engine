import { Euler } from '../math/Euler';
import { Quaternion } from '../math/Quaternion';
import { Vector3 } from '../math/Vector3';

export class Transform3D {
  public x: number;

  public y: number;

  public z: number;

  public scaleX: number;

  public scaleY: number;

  public scaleZ: number;

  #rotation = Quaternion.Identity;

  constructor(init?: Partial<Transform3D>) {
    this.x = init?.x ?? 0;
    this.y = init?.y ?? 0;
    this.z = init?.z ?? 0;
    this.rotation = init?.rotation ?? Quaternion.Identity;
    this.scaleX = init?.scaleX ?? 1;
    this.scaleY = init?.scaleY ?? 1;
    this.scaleZ = init?.scaleZ ?? 1;
  }

  /** The rotation of the entity, with a length of 1. Set a new quaternion to turn it. */
  get rotation(): Quaternion {
    return this.#rotation;
  }

  /** Keeps the normalized rotation, which is the rotation that Rust gets. */
  set rotation(rotation: Quaternion) {
    const { x, y, z, w } = rotation;
    if (x === 0 && y === 0 && z === 0 && w === 0) {
      throw new RangeError(
        'Transform3D.rotation needs a quaternion with a length, such as Quaternion.Identity. ' +
          `It got (${x}, ${y}, ${z}, ${w}).`,
      );
    }
    this.#rotation = rotation.normalized();
  }

  get position(): Vector3 {
    return new Vector3(this.x, this.y, this.z);
  }

  set position(v: Vector3) {
    this.x = v.x;
    this.y = v.y;
    this.z = v.z;
  }

  translate(dx: number, dy: number, dz: number): void {
    this.x += dx;
    this.y += dy;
    this.z += dz;
  }

  /** The angles of the rotation in the default order of `Euler` (yaw, then pitch, then roll). */
  get euler(): Euler {
    return Euler.fromQuaternion(this.rotation);
  }

  setEuler(euler: Euler): void {
    this.rotation = Quaternion.fromEuler(euler);
  }

  /** Turns `angle` radians around the world Y axis, as Bevy's `Transform::rotate_y`. */
  rotateY(angle: number): void {
    this.rotation = Quaternion.fromAxisAngle(Vector3.Up, angle).multiply(this.rotation);
  }

  /** Turns -Z to `target`, with the top of the entity to `up`. See `Quaternion.lookRotation()`. */
  lookAt(target: Vector3, up: Vector3 = Vector3.Up): void {
    this.rotation = Quaternion.lookRotation(target.sub(this.position), up);
  }

  setScale(sx: number, sy?: number, sz?: number): void {
    this.scaleX = sx;
    this.scaleY = sy ?? sx;
    this.scaleZ = sz ?? sx;
  }
}
