import type { MeshPath } from '../assets/MeshPath';
import { Color } from '../math/Color';
import { MeshSource, type MeshSourceWire } from '../runtime/MeshSource';

export type MeshShape3D = 'cube' | 'sphere' | 'plane' | 'cylinder' | 'pyramid';

export type AlphaMode = 'opaque' | 'mask' | 'blend';

export type Mesh3DOptions = Partial<
  Pick<
    Mesh3D,
    | 'albedo'
    | 'metallic'
    | 'roughness'
    | 'emissive'
    | 'emissiveStrength'
    | 'alphaMode'
    | 'alphaCutoff'
    | 'doubleSided'
    | 'visible'
  >
> &
  ({ shape?: MeshShape3D; mesh?: never } | { mesh: MeshPath; shape?: never });

export class Mesh3D {
  declare private readonly engineDataBrand: void;

  private source: MeshSourceWire;

  get shape(): MeshShape3D | null {
    return 'shape' in this.source ? this.source.shape : null;
  }

  set shape(value: MeshShape3D) {
    this.source = { shape: value };
  }

  get mesh(): MeshPath | null {
    return 'mesh' in this.source ? (this.source.mesh as MeshPath) : null;
  }

  set mesh(value: MeshPath) {
    this.source = { mesh: value };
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

  public alphaMode: AlphaMode;

  private cutoff = 0.5;

  /** A finite number at or above 0. The default is 0.5. */
  get alphaCutoff(): number {
    return this.cutoff;
  }

  set alphaCutoff(value: number) {
    if (!Number.isFinite(value) || !Number.isFinite(Math.fround(value)) || value < 0) {
      throw new RangeError(
        `Mesh3D.alphaCutoff needs a finite number at or above 0, such as 0.5. It got ${value}.`,
      );
    }
    this.cutoff = value;
  }

  public doubleSided: boolean;

  public visible: boolean;

  constructor(init?: Mesh3DOptions) {
    const { mesh, shape = 'cube' } = init ?? {};
    this.source = mesh === undefined ? { shape } : { mesh };
    this.albedo = init?.albedo ? init.albedo.clone() : Color.White.clone();
    this.metallic = init?.metallic ?? 0.2;
    this.roughness = init?.roughness ?? 0.4;
    this.emissive = init?.emissive ? init.emissive.clone() : this.albedo.clone();
    this.emissiveStrength = init?.emissiveStrength ?? 0.0;
    this.alphaMode = init?.alphaMode ?? 'opaque';
    this.alphaCutoff = init?.alphaCutoff ?? 0.5;
    this.doubleSided = init?.doubleSided ?? false;
    this.visible = init?.visible ?? true;
  }
}
