import { Color } from '../math/Color';
import { MeshSource, type MeshSourceWire } from '../runtime/MeshSource';

export type MeshShape3D = 'cube' | 'sphere' | 'plane' | 'cylinder' | 'pyramid';

export class Mesh3D {
  declare private readonly engineDataBrand: void;

  private source: MeshSourceWire;

  get shape(): MeshShape3D | null {
    return 'shape' in this.source ? this.source.shape : null;
  }

  set shape(value: MeshShape3D) {
    this.source = { shape: value };
  }

  /** @internal */
  get [MeshSource](): MeshSourceWire {
    return this.source;
  }

  /** @internal */
  set [MeshSource](value: MeshSourceWire) {
    this.source = value;
  }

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
    this.source = { shape: init?.shape ?? 'cube' };
    this.albedo = init?.albedo ? init.albedo.clone() : Color.White.clone();
    this.metallic = init?.metallic ?? 0.2;
    this.roughness = init?.roughness ?? 0.4;
    this.emissive = init?.emissive ? init.emissive.clone() : this.albedo.clone();
    this.emissiveStrength = init?.emissiveStrength ?? 0.0;
    this.visible = init?.visible ?? true;
  }
}
