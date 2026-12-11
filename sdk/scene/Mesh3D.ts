import { checkMaterialTexturePath } from '../assets/checkMaterialTexturePath';
import { copyTextureLink, type TextureLink } from '../render/TextureLink';
import type { MeshPath } from '../assets/MeshPath';
import { Color } from '../math/Color';
import { MeshSource, type MeshSourceWire } from '../runtime/MeshSource';

export type MeshShape3D = 'cube' | 'sphere' | 'plane' | 'cylinder' | 'pyramid';

export type AlphaMode = 'opaque' | 'mask' | 'blend';

export type TextureMapping = 'mesh' | 'screen';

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
    | 'baseColorTexture'
    | 'emissiveTexture'
    | 'textureMapping'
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
    if (this.shape !== value) this.clearTextures();
    this.source = { shape: value };
  }

  get mesh(): MeshPath | null {
    return 'mesh' in this.source ? (this.source.mesh as MeshPath) : null;
  }

  set mesh(value: MeshPath) {
    if (this.mesh !== value) this.clearTextures();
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

  private baseColorLink: TextureLink<'material'> | null = null;

  private emissiveLink: TextureLink<'material'> | null = null;

  private mapping: TextureMapping = 'mesh';

  get baseColorTexture(): TextureLink<'material'> | null {
    return this.baseColorLink;
  }

  set baseColorTexture(value: TextureLink<'material'> | null) {
    this.baseColorLink =
      value === null
        ? null
        : copyTextureLink<'material'>('Mesh3D.baseColorTexture', value, checkMaterialTexturePath);
  }

  get emissiveTexture(): TextureLink<'material'> | null {
    return this.emissiveLink;
  }

  set emissiveTexture(value: TextureLink<'material'> | null) {
    this.emissiveLink =
      value === null
        ? null
        : copyTextureLink<'material'>('Mesh3D.emissiveTexture', value, checkMaterialTexturePath);
  }

  get textureMapping(): TextureMapping {
    return this.mapping;
  }

  set textureMapping(value: TextureMapping) {
    if (value !== 'mesh' && value !== 'screen') {
      throw new Error(
        `Mesh3D.textureMapping needs mesh or screen, such as mesh. It got ${String(value)}.`,
      );
    }
    this.mapping = value;
  }

  private clearTextures(): void {
    this.baseColorLink = null;
    this.emissiveLink = null;
    this.mapping = 'mesh';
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
    this.baseColorTexture = init?.baseColorTexture ?? null;
    this.emissiveTexture = init?.emissiveTexture ?? null;
    this.textureMapping = init?.textureMapping === undefined ? 'mesh' : init.textureMapping;
  }
}
