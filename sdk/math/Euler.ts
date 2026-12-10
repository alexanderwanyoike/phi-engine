import type { Quaternion } from './Quaternion';

/**
 * The sequence of the turns. Each turn is around a local axis of the entity after the turns
 * before it, as in glam `EulerRot`, three.js `Euler.order` and Godot `rotation_order`.
 */
export type EulerOrder = 'XYZ' | 'XZY' | 'YXZ' | 'YZX' | 'ZXY' | 'ZYX';

/** Yaw, then pitch, then roll, as Godot 4. */
const DEFAULT_ORDER: EulerOrder = 'YXZ';

/** The axis (0 is X, 1 is Y, 2 is Z) of each turn in the sequence of each order. */
const SEQUENCES: Record<EulerOrder, readonly [number, number, number]> = {
  XYZ: [0, 1, 2],
  XZY: [0, 2, 1],
  YXZ: [1, 0, 2],
  YZX: [1, 2, 0],
  ZXY: [2, 0, 1],
  ZYX: [2, 1, 0],
};

/**
 * glam uses this `f32` limit to find a pitch of 90 degrees. The same limit gives the same
 * angles as glam near that pitch.
 */
const LOCK_LIMIT = 16 * 1.1920929e-7;

/** The columns of the rotation matrix of `q`, as glam `Mat3::from_quat`. */
function rotationColumns({ x, y, z, w }: Quaternion): number[][] {
  const x2 = x + x;
  const y2 = y + y;
  const z2 = z + z;
  const xx = x * x2;
  const xy = x * y2;
  const xz = x * z2;
  const yy = y * y2;
  const yz = y * z2;
  const zz = z * z2;
  const wx = w * x2;
  const wy = w * y2;
  const wz = w * z2;
  return [
    [1 - (yy + zz), xy + wz, xz - wy],
    [xy - wz, 1 - (xx + zz), yz + wx],
    [xz + wy, yz - wx, 1 - (xx + yy)],
  ];
}

/**
 * Three angles in radians that write a 3D rotation, with the order of the turns. An `Euler` is
 * for people and agents to write and read a rotation. An entity keeps its rotation as a
 * `Quaternion`.
 *
 * ```ts
 * this.transform3d.setEuler(Euler.fromDegrees(0, 90, 0));
 * ```
 *
 * The form of `Euler`, with three angles and an order, is from three.js `Euler` (MIT).
 * `Euler.fromQuaternion()` copies glam 0.29 `Quat::to_euler` (MIT or Apache-2.0).
 * It uses Ken Shoemake's "Euler angle conversion", Graphics Gems IV, 1994. See THIRD_PARTY.md.
 */
export class Euler {
  /** The turn around the X axis (pitch). */
  readonly x: number;

  /** The turn around the Y axis (yaw). */
  readonly y: number;

  /** The turn around the Z axis (roll). */
  readonly z: number;

  readonly order: EulerOrder;

  constructor(x = 0, y = 0, z = 0, order: EulerOrder = DEFAULT_ORDER) {
    if (!Number.isFinite(x) || !Number.isFinite(y) || !Number.isFinite(z)) {
      throw new RangeError(
        'new Euler needs finite angles in radians, such as new Euler(0, Math.PI / 2, 0). ' +
          `It got (${x}, ${y}, ${z}).`,
      );
    }
    this.x = x;
    this.y = y;
    this.z = z;
    this.order = order;
    Object.freeze(this);
  }

  static fromDegrees(x: number, y: number, z: number, order: EulerOrder = DEFAULT_ORDER): Euler {
    if (!Number.isFinite(x) || !Number.isFinite(y) || !Number.isFinite(z)) {
      throw new RangeError(
        'Euler.fromDegrees needs finite angles in degrees, such as Euler.fromDegrees(0, 90, 0). ' +
          `It got (${x}, ${y}, ${z}).`,
      );
    }
    const radians = Math.PI / 180;
    return new Euler(x * radians, y * radians, z * radians, order);
  }

  /**
   * The angles of `q` in `order`. Near a pitch of 90 degrees in the default order, the yaw and
   * the roll turn around the same axis. The angles then give all of that turn to the yaw and a
   * roll of 0, as glam does.
   */
  static fromQuaternion(q: Quaternion, order: EulerOrder = DEFAULT_ORDER): Euler {
    const [i, j, k] = SEQUENCES[order];
    const m = rotationColumns(q);
    const cy = Math.sqrt(m[i][i] * m[i][i] + m[j][i] * m[j][i]);
    const sequence =
      cy > LOCK_LIMIT
        ? [Math.atan2(m[k][j], m[k][k]), Math.atan2(-m[k][i], cy), Math.atan2(m[j][i], m[i][i])]
        : [Math.atan2(-m[j][k], m[j][j]), Math.atan2(-m[k][i], cy), 0];
    // Shoemake turns the other way in the orders that follow X, Y and Z around (XYZ, YZX, ZXY).
    const sign = j === (i + 1) % 3 ? -1 : 1;
    const angles = [0, 0, 0];
    angles[i] = sign * sequence[0];
    angles[j] = sign * sequence[1];
    angles[k] = sign * sequence[2];
    return new Euler(angles[0], angles[1], angles[2], order);
  }
}
