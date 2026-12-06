export class Vector2 {
  public x: number;

  public y: number;

  constructor(x = 0, y = 0) {
    this.x = x;
    this.y = y;
  }

  static readonly Zero = Object.freeze(new Vector2(0, 0));

  static readonly One = Object.freeze(new Vector2(1, 1));

  static readonly Right = Object.freeze(new Vector2(1, 0));

  static readonly Up = Object.freeze(new Vector2(0, 1));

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
