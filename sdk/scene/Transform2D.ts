import { Vector2 } from '../math/Vector2';

export class Transform2D {
  public x: number;

  public y: number;

  public rotation: number;

  public scaleX: number;

  public scaleY: number;

  public z: number;

  constructor(init?: Partial<Transform2D>) {
    this.x = init?.x ?? 0;
    this.y = init?.y ?? 0;
    this.rotation = init?.rotation ?? 0;
    this.scaleX = init?.scaleX ?? 1;
    this.scaleY = init?.scaleY ?? 1;
    this.z = init?.z ?? 0;
  }

  get position(): Vector2 {
    return new Vector2(this.x, this.y);
  }

  set position(v: Vector2) {
    this.x = v.x;
    this.y = v.y;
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
