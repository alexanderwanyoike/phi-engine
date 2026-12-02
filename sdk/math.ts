export class Vector2 {
  public x: number;

  public y: number;

  constructor(x = 0, y = 0) {
    this.x = x;
    this.y = y;
  }

  static readonly ZERO = new Vector2(0, 0);

  static readonly ONE = new Vector2(1, 1);

  static readonly RIGHT = new Vector2(1, 0);

  static readonly UP = new Vector2(0, 1);

  static fromAngle(radians: number): Vector2 {
    return new Vector2(Math.cos(radians), Math.sin(radians));
  }

  clone(): Vector2 {
    return new Vector2(this.x, this.y);
  }

  length(): number {
    return Math.hypot(this.x, this.y);
  }

  lengthSquared(): number {
    return this.x * this.x + this.y * this.y;
  }

  normalized(): Vector2 {
    const len = this.length();
    return len > 1e-6 ? new Vector2(this.x / len, this.y / len) : new Vector2(0, 0);
  }

  add(other: Vector2): Vector2 {
    return new Vector2(this.x + other.x, this.y + other.y);
  }

  sub(other: Vector2): Vector2 {
    return new Vector2(this.x - other.x, this.y - other.y);
  }

  scale(scalar: number): Vector2 {
    return new Vector2(this.x * scalar, this.y * scalar);
  }

  distanceTo(other: Vector2): number {
    return Math.hypot(this.x - other.x, this.y - other.y);
  }

  angle(): number {
    return Math.atan2(this.y, this.x);
  }
}

export class Vector3 {
  public x: number;

  public y: number;

  public z: number;

  constructor(x = 0, y = 0, z = 0) {
    this.x = x;
    this.y = y;
    this.z = z;
  }

  static readonly ZERO = new Vector3(0, 0, 0);

  static readonly ONE = new Vector3(1, 1, 1);

  static readonly UP = new Vector3(0, 1, 0);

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

  toTuple(): [number, number, number] {
    return [this.x, this.y, this.z];
  }
}

export class Color {
  public r: number;

  public g: number;

  public b: number;

  public a: number;

  constructor(r = 1, g = 1, b = 1, a = 1) {
    this.r = r;
    this.g = g;
    this.b = b;
    this.a = a;
  }

  static readonly WHITE = new Color(1, 1, 1, 1);

  static readonly BLACK = new Color(0, 0, 0, 1);

  static readonly NEON_CYAN = new Color(0.06, 0.94, 1.0, 1.0);

  static readonly NEON_MAGENTA = new Color(1.0, 0.1, 0.66, 1.0);

  static readonly NEON_ORANGE = new Color(1.0, 0.38, 0.06, 1.0);

  static readonly NEON_LIME = new Color(0.22, 1.0, 0.32, 1.0);

  static readonly NEON_GOLD = new Color(1.0, 0.86, 0.18, 1.0);

  static readonly DANGER_RED = new Color(1.0, 0.18, 0.28, 1.0);

  static readonly SLATE_METAL = new Color(0.16, 0.2, 0.28, 1.0);

  withAlpha(a: number): Color {
    return new Color(this.r, this.g, this.b, a);
  }

  clone(): Color {
    return new Color(this.r, this.g, this.b, this.a);
  }

  toArray(): [number, number, number, number] {
    return [this.r, this.g, this.b, this.a];
  }
}
