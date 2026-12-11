import type { Euler } from './Euler';
import { Vector3 } from './Vector3';

type Axis = readonly [number, number, number];

/** glam stops the slerp below this angle, because the sine of the angle is then almost 0. */
const SLERP_DOT_LIMIT = 1 - 1.1920929e-7;

function cross(a: Axis, b: Axis): Axis {
  return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
}

/** glam `try_normalize`: null for a vector with no length or with a length that is not finite. */
function tryNormalize(v: Axis): Axis | null {
  const largest = Math.max(Math.abs(v[0]), Math.abs(v[1]), Math.abs(v[2]));
  if (largest === 0 || !Number.isFinite(largest)) return null;
  const x = v[0] / largest;
  const y = v[1] / largest;
  const z = v[2] / largest;
  const length = Math.sqrt(x * x + y * y + z * z);
  return [x / length, y / length, z / length];
}

// glam `Vec3::any_orthonormal_vector`. See https://graphics.pixar.com/library/OrthonormalB/paper.pdf
function anyOrthonormal(v: Axis): Axis {
  const sign = v[2] >= 0 ? 1 : -1;
  const a = -1 / (sign + v[2]);
  const b = v[0] * v[1] * a;
  return [b, sign + v[1] * v[1] * a, -v[1]];
}

export function normalizedQuaternionValues(
  rotation: Readonly<{ x: number; y: number; z: number; w: number }>,
  call: string,
): [number, number, number, number] {
  const { x, y, z, w } = rotation;
  const largest = Math.max(Math.abs(x), Math.abs(y), Math.abs(z), Math.abs(w));
  if (!Number.isFinite(largest) || largest === 0) {
    const required = largest === 0 ? 'a quaternion with a length' : 'a finite quaternion';
    throw new RangeError(
      `${call} needs ${required}, such as Quaternion.Identity. It got (${x}, ${y}, ${z}, ${w}).`,
    );
  }
  // Division by the largest number first keeps the squared length of a large quaternion finite.
  const scaledX = x / largest;
  const scaledY = y / largest;
  const scaledZ = z / largest;
  const scaledW = w / largest;
  const length = Math.sqrt(
    scaledX * scaledX + scaledY * scaledY + scaledZ * scaledZ + scaledW * scaledW,
  );
  return [scaledX / length, scaledY / length, scaledZ / length, scaledW / length];
}

export function requireFiniteVector(vector: Vector3, requirement: string, example: string): void {
  const { x, y, z } = vector;
  if (![x, y, z].every(Number.isFinite)) {
    throw new RangeError(`${requirement}, such as ${example}. It got (${x}, ${y}, ${z}).`);
  }
}

/**
 * A 3D rotation as a unit quaternion. A quaternion does not change, and each method gives a new one.
 * Use `Euler` to write or read a rotation as angles.
 *
 * ```ts
 * const turn = Quaternion.fromAxisAngle(Vector3.Up, Math.PI / 2);
 * const forward = turn.rotate(new Vector3(0, 0, -1));
 * ```
 *
 * The maths of `fromAxisAngle()`, `multiply()`, `inverse()`, `slerp()` and `rotate()` is copied from glam 0.29
 * `Quat`, and `lookRotation()` from Bevy 0.19 `Transform::look_to` (both MIT or Apache-2.0).
 * `fromEuler()` is copied from three.js `Quaternion.setFromEuler` (MIT). See THIRD_PARTY.md.
 */
export class Quaternion {
  readonly x: number;

  readonly y: number;

  readonly z: number;

  readonly w: number;

  /** The default is the identity, which does not turn. */
  constructor(x = 0, y = 0, z = 0, w = 1) {
    if (![x, y, z, w].every(Number.isFinite)) {
      throw new RangeError(
        'new Quaternion needs finite numbers, such as new Quaternion(0, 0, 0, 1). ' +
          `It got (${x}, ${y}, ${z}, ${w}).`,
      );
    }
    this.x = x;
    this.y = y;
    this.z = z;
    this.w = w;
    Object.freeze(this);
  }

  static readonly Identity = new Quaternion();

  /** The rotation of the angles of `euler`, in the order of `euler`. */
  static fromEuler(euler: Euler): Quaternion {
    const c1 = Math.cos(euler.x / 2);
    const c2 = Math.cos(euler.y / 2);
    const c3 = Math.cos(euler.z / 2);
    const s1 = Math.sin(euler.x / 2);
    const s2 = Math.sin(euler.y / 2);
    const s3 = Math.sin(euler.z / 2);
    switch (euler.order) {
      case 'XYZ':
        return new Quaternion(
          s1 * c2 * c3 + c1 * s2 * s3,
          c1 * s2 * c3 - s1 * c2 * s3,
          c1 * c2 * s3 + s1 * s2 * c3,
          c1 * c2 * c3 - s1 * s2 * s3,
        );
      case 'YXZ':
        return new Quaternion(
          s1 * c2 * c3 + c1 * s2 * s3,
          c1 * s2 * c3 - s1 * c2 * s3,
          c1 * c2 * s3 - s1 * s2 * c3,
          c1 * c2 * c3 + s1 * s2 * s3,
        );
      case 'ZXY':
        return new Quaternion(
          s1 * c2 * c3 - c1 * s2 * s3,
          c1 * s2 * c3 + s1 * c2 * s3,
          c1 * c2 * s3 + s1 * s2 * c3,
          c1 * c2 * c3 - s1 * s2 * s3,
        );
      case 'ZYX':
        return new Quaternion(
          s1 * c2 * c3 - c1 * s2 * s3,
          c1 * s2 * c3 + s1 * c2 * s3,
          c1 * c2 * s3 - s1 * s2 * c3,
          c1 * c2 * c3 + s1 * s2 * s3,
        );
      case 'YZX':
        return new Quaternion(
          s1 * c2 * c3 + c1 * s2 * s3,
          c1 * s2 * c3 + s1 * c2 * s3,
          c1 * c2 * s3 - s1 * s2 * c3,
          c1 * c2 * c3 - s1 * s2 * s3,
        );
      case 'XZY':
        return new Quaternion(
          s1 * c2 * c3 - c1 * s2 * s3,
          c1 * s2 * c3 - s1 * c2 * s3,
          c1 * c2 * s3 + s1 * s2 * c3,
          c1 * c2 * c3 + s1 * s2 * s3,
        );
    }
  }

  /** A turn of `angle` radians around `axis`. The axis needs a length, but not a length of 1. */
  static fromAxisAngle(axis: Vector3, angle: number): Quaternion {
    if (!Number.isFinite(angle)) {
      throw new RangeError(
        'Quaternion.fromAxisAngle needs a finite angle in radians, such as Math.PI / 2. ' +
          `It got ${angle}.`,
      );
    }
    const unit = tryNormalize([axis.x, axis.y, axis.z]);
    if (!unit) {
      throw new RangeError(
        'Quaternion.fromAxisAngle needs an axis with a length, such as Vector3.Up. ' +
          `It got (${axis.x}, ${axis.y}, ${axis.z}).`,
      );
    }
    const s = Math.sin(angle / 2);
    return new Quaternion(unit[0] * s, unit[1] * s, unit[2] * s, Math.cos(angle / 2));
  }

  /**
   * The rotation that turns -Z to `forward`, with its top to `up`. A `forward` with no length
   * gives -Z, and an `up` along `forward` gives another up, as Bevy's `Transform::look_to` does.
   */
  static lookRotation(forward: Vector3, up: Vector3 = Vector3.Up): Quaternion {
    requireFiniteVector(
      forward,
      'Quaternion.lookRotation needs a finite forward vector',
      'new Vector3(0, 0, -1)',
    );
    requireFiniteVector(up, 'Quaternion.lookRotation needs a finite up vector', 'Vector3.Up');
    const direction = tryNormalize([forward.x, forward.y, forward.z]) ?? [0, 0, -1];
    const back: Axis = [-direction[0], -direction[1], -direction[2]];
    const top = tryNormalize([up.x, up.y, up.z]) ?? [0, 1, 0];
    const right = tryNormalize(cross(top, back)) ?? anyOrthonormal(top);
    return Quaternion.fromRotationAxes(right, cross(back, right), back);
  }

  /** glam `Quat::from_rotation_axes`, which is based on DirectXMath `XMQuaternionRotationMatrix`. */
  private static fromRotationAxes(xAxis: Axis, yAxis: Axis, zAxis: Axis): Quaternion {
    const [m00, m01, m02] = xAxis;
    const [m10, m11, m12] = yAxis;
    const [m20, m21, m22] = zAxis;
    if (m22 <= 0) {
      const dif10 = m11 - m00;
      const omm22 = 1 - m22;
      if (dif10 <= 0) {
        const fourXSq = omm22 - dif10;
        const inv4x = 0.5 / Math.sqrt(fourXSq);
        return new Quaternion(
          fourXSq * inv4x,
          (m01 + m10) * inv4x,
          (m02 + m20) * inv4x,
          (m12 - m21) * inv4x,
        );
      }
      const fourYSq = omm22 + dif10;
      const inv4y = 0.5 / Math.sqrt(fourYSq);
      return new Quaternion(
        (m01 + m10) * inv4y,
        fourYSq * inv4y,
        (m12 + m21) * inv4y,
        (m20 - m02) * inv4y,
      );
    }
    const sum10 = m11 + m00;
    const opm22 = 1 + m22;
    if (sum10 <= 0) {
      const fourZSq = opm22 - sum10;
      const inv4z = 0.5 / Math.sqrt(fourZSq);
      return new Quaternion(
        (m02 + m20) * inv4z,
        (m12 + m21) * inv4z,
        fourZSq * inv4z,
        (m01 - m10) * inv4z,
      );
    }
    const fourWSq = opm22 + sum10;
    const inv4w = 0.5 / Math.sqrt(fourWSq);
    return new Quaternion(
      (m12 - m21) * inv4w,
      (m20 - m02) * inv4w,
      (m01 - m10) * inv4w,
      fourWSq * inv4w,
    );
  }

  /** The rotation of `other` and then this rotation. */
  multiply(other: Quaternion): Quaternion {
    const { x: x0, y: y0, z: z0, w: w0 } = this;
    const { x: x1, y: y1, z: z1, w: w1 } = other;
    return new Quaternion(
      w0 * x1 + x0 * w1 + y0 * z1 - z0 * y1,
      w0 * y1 - x0 * z1 + y0 * w1 + z0 * x1,
      w0 * z1 + x0 * y1 - y0 * x1 + z0 * w1,
      w0 * w1 - x0 * x1 - y0 * y1 - z0 * z1,
    );
  }

  /** The rotation that turns back this rotation. */
  inverse(): Quaternion {
    const { x, y, z, w } = this;
    // As in glam Quat::inverse, the conjugate is the inverse of a unit quaternion.
    if (Math.abs(x * x + y * y + z * z + w * w - 1) > 2e-4) {
      throw new RangeError(
        `Quaternion.inverse needs a unit quaternion, such as Quaternion.Identity. It got (${x}, ${y}, ${z}, ${w}).`,
      );
    }
    return new Quaternion(-x, -y, -z, w);
  }

  /** The rotation at `t` (0 to 1) on the short way from this rotation to `to`. */
  slerp(to: Quaternion, t: number): Quaternion {
    if (!Number.isFinite(t)) {
      throw new RangeError(
        `Quaternion.slerp needs a finite interpolation value, such as 0.5. It got ${t}.`,
      );
    }
    const dot = this.x * to.x + this.y * to.y + this.z * to.z + this.w * to.w;
    // `to` and `-to` are the same rotation. A positive dot gives the short way.
    const sign = dot < 0 ? -1 : 1;
    const mix = (scale: number, toScale: number) =>
      new Quaternion(
        this.x * scale + to.x * toScale,
        this.y * scale + to.y * toScale,
        this.z * scale + to.z * toScale,
        this.w * scale + to.w * toScale,
      );
    if (dot * sign > SLERP_DOT_LIMIT) {
      return mix(1 - t, t * sign).normalized();
    }
    const theta = Math.acos(dot * sign);
    const thetaSin = Math.sin(theta);
    return mix(Math.sin(theta * (1 - t)) / thetaSin, (Math.sin(theta * t) / thetaSin) * sign);
  }

  /** `v` turned by this rotation. */
  rotate(v: Vector3): Vector3 {
    const { x, y, z, w } = this;
    const b: Axis = [x, y, z];
    const b2 = x * x + y * y + z * z;
    const vDotB2 = (v.x * x + v.y * y + v.z * z) * 2;
    const c = cross(b, [v.x, v.y, v.z]);
    const ww = w * w - b2;
    return new Vector3(
      v.x * ww + x * vDotB2 + c[0] * w * 2,
      v.y * ww + y * vDotB2 + c[1] * w * 2,
      v.z * ww + z * vDotB2 + c[2] * w * 2,
    );
  }

  /** The same rotation with a length of 1. A quaternion with no length throws a `RangeError`. */
  normalized(): Quaternion {
    return new Quaternion(...normalizedQuaternionValues(this, 'Quaternion.normalized'));
  }

  toArray(): [number, number, number, number] {
    return [this.x, this.y, this.z, this.w];
  }
}
