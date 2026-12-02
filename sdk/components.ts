import { Color } from './Color';
import { Vector2 } from './Vector2';
import { Vector3 } from './Vector3';

export type Shape2D = 'quad' | 'circle' | 'ring' | 'diamond' | 'triangle';
export type MeshShape3D = 'cube' | 'sphere' | 'plane' | 'cylinder' | 'pyramid';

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

export class Sprite2D {
  public color: Color;

  public emissive: number;

  public shape: Shape2D;

  public visible: boolean;

  constructor(init?: { color?: Color; emissive?: number; shape?: Shape2D; visible?: boolean }) {
    this.color = init?.color ? init.color.clone() : Color.WHITE.clone();
    this.emissive = init?.emissive ?? 1.0;
    this.shape = init?.shape ?? 'quad';
    this.visible = init?.visible ?? true;
  }
}

export class Mesh3D {
  public shape: MeshShape3D;

  public albedo: Color;

  public metallic: number;

  public roughness: number;

  public emissive: Color;

  public emissiveStrength: number;

  public visible: boolean;

  constructor(init?: {
    shape?: MeshShape3D;
    albedo?: Color;
    metallic?: number;
    roughness?: number;
    emissive?: Color;
    emissiveStrength?: number;
    visible?: boolean;
  }) {
    this.shape = init?.shape ?? 'cube';
    this.albedo = init?.albedo ? init.albedo.clone() : Color.WHITE.clone();
    this.metallic = init?.metallic ?? 0.2;
    this.roughness = init?.roughness ?? 0.4;
    this.emissive = init?.emissive ? init.emissive.clone() : this.albedo.clone();
    this.emissiveStrength = init?.emissiveStrength ?? 0.0;
    this.visible = init?.visible ?? true;
  }
}

export class PointLight {
  public color: Color;

  public intensity: number;

  public radius: number;

  constructor(color: Color = Color.WHITE, intensity = 8.0, radius = 14.0) {
    this.color = color.clone();
    this.intensity = intensity;
    this.radius = radius;
  }
}
