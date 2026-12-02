import { Vector3 } from '../math/Vector3';

export class Transform3D {
  public x: number;

  public y: number;

  public z: number;

  /** Euler rotation in radians (XYZ). */
  public rotX: number;

  public rotY: number;

  public rotZ: number;

  public scaleX: number;

  public scaleY: number;

  public scaleZ: number;

  constructor(init?: Partial<Transform3D>) {
    this.x = init?.x ?? 0;
    this.y = init?.y ?? 0;
    this.z = init?.z ?? 0;
    this.rotX = init?.rotX ?? 0;
    this.rotY = init?.rotY ?? 0;
    this.rotZ = init?.rotZ ?? 0;
    this.scaleX = init?.scaleX ?? 1;
    this.scaleY = init?.scaleY ?? 1;
    this.scaleZ = init?.scaleZ ?? 1;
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

  setScale(sx: number, sy?: number, sz?: number): void {
    this.scaleX = sx;
    this.scaleY = sy ?? sx;
    this.scaleZ = sz ?? sx;
  }
}
