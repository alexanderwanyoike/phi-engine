export class Vector3 {
  public x: number;

  public y: number;

  public z: number;

  constructor(x = 0, y = 0, z = 0) {
    this.x = x;
    this.y = y;
    this.z = z;
  }

  static readonly Zero = Object.freeze(new Vector3(0, 0, 0));

  static readonly One = Object.freeze(new Vector3(1, 1, 1));

  static readonly Up = Object.freeze(new Vector3(0, 1, 0));

  clone(): Vector3 {
    return new Vector3(this.x, this.y, this.z);
  }

  length(): number {
    return Math.hypot(this.x, this.y, this.z);
  }

  normalized(): Vector3 {
    const len = this.length();
    return len > 1e-6
      ? new Vector3(this.x / len, this.y / len, this.z / len)
      : new Vector3(0, 0, 0);
  }

  add(other: Vector3): Vector3 {
    return new Vector3(this.x + other.x, this.y + other.y, this.z + other.z);
  }

  sub(other: Vector3): Vector3 {
    return new Vector3(this.x - other.x, this.y - other.y, this.z - other.z);
  }

  scale(scalar: number): Vector3 {
    return new Vector3(this.x * scalar, this.y * scalar, this.z * scalar);
  }

  distanceTo(other: Vector3): number {
    return Math.hypot(this.x - other.x, this.y - other.y, this.z - other.z);
  }

  lerp(target: Vector3, t: number): Vector3 {
    const c = Math.max(0, Math.min(1, t));
    return new Vector3(
      this.x + (target.x - this.x) * c,
      this.y + (target.y - this.y) * c,
      this.z + (target.z - this.z) * c,
    );
  }

  toArray(): [number, number, number] {
    return [this.x, this.y, this.z];
  }
}
