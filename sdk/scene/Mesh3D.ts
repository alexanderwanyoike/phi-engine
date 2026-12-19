import type { Mesh3DOptions } from './Mesh3DOptions';
import type { TextureMapping } from './TextureMapping';
import { checkMaterialTexturePath } from '../assets/checkMaterialTexturePath';
import type { MaterialTexture } from '../render/MaterialTexture';
import { copyTextureLink } from '../render/TextureLink';
import type { MeshPath } from '../assets/MeshPath';
import { checkMeshPath } from '../assets/checkMeshPath';
import { Color } from '../math/Color';
import { MeshSource, type MeshSourceWire } from '../runtime/MeshSource';
import { checkOptions } from '../runtime/checkOptions';

export type MeshShape3D = 'cube' | 'sphere' | 'plane' | 'cylinder' | 'pyramid';

export type AlphaMode = 'opaque' | 'mask' | 'blend';

const Shapes: readonly unknown[] = ['cube', 'sphere', 'plane', 'cylinder', 'pyramid'];

const AlphaModes: readonly unknown[] = ['opaque', 'mask', 'blend'];

const OptionFields = Object.keys({
  shape: true,
  mesh: true,
  albedo: true,
  metallic: true,
  roughness: true,
  emissive: true,
  emissiveStrength: true,
  alphaMode: true,
  alphaCutoff: true,
  doubleSided: true,
  visible: true,
  baseColorTexture: true,
  emissiveTexture: true,
  textureMapping: true,
  unlit: true,
  metallicRoughnessTexture: true,
  occlusionTexture: true,
  occlusionStrength: true,
  normalTexture: true,
  normalScale: true,
} satisfies Record<keyof Mesh3DOptions, true>);

function link(property: string, value: MaterialTexture | null): MaterialTexture | null {
  return value === null
    ? null
    : copyTextureLink<'material'>(`Mesh3D.${property}`, value, checkMaterialTexturePath);
}

function checkShape(value: unknown): MeshShape3D {
  if (!Shapes.includes(value)) {
    throw new Error(
      `Mesh3D.shape needs cube, sphere, plane, cylinder or pyramid, such as cube. It got ${JSON.stringify(value)}.`,
    );
  }
  return value as MeshShape3D;
}

export class Mesh3D {
  declare private readonly engineDataBrand: void;

  private source: MeshSourceWire;

  get shape(): MeshShape3D | null {
    return 'shape' in this.source ? this.source.shape : null;
  }

  set shape(value: MeshShape3D) {
    const shape = checkShape(value);
    if (this.shape !== shape) this.clearTextures();
    this.source = { shape };
  }

  get mesh(): MeshPath | null {
    return 'mesh' in this.source ? (this.source.mesh as MeshPath) : null;
  }

  set mesh(value: MeshPath) {
    const mesh = checkMeshPath('Mesh3D.mesh', value);
    if (this.mesh !== mesh) this.clearTextures();
    this.source = { mesh };
  }

  /** @internal */
  get [MeshSource](): MeshSourceWire {
    return this.source;
  }

  /** @internal */
  set [MeshSource](value: MeshSourceWire) {
    this.source = value;
  }

  private baseColorLink: MaterialTexture | null = null;

  private emissiveLink: MaterialTexture | null = null;

  private mapping: TextureMapping = 'mesh';

  get baseColorTexture(): MaterialTexture | null {
    return this.baseColorLink;
  }

  set baseColorTexture(value: MaterialTexture | null) {
    this.baseColorLink = link('baseColorTexture', value);
  }

  get emissiveTexture(): MaterialTexture | null {
    return this.emissiveLink;
  }

  set emissiveTexture(value: MaterialTexture | null) {
    this.emissiveLink = link('emissiveTexture', value);
  }

  private metallicRoughnessLink: MaterialTexture | null = null;

  private occlusionLink: MaterialTexture | null = null;

  private normalLink: MaterialTexture | null = null;

  /** Metal in the blue channel and roughness in the green channel, as in glTF. */
  get metallicRoughnessTexture(): MaterialTexture | null {
    return this.metallicRoughnessLink;
  }

  set metallicRoughnessTexture(value: MaterialTexture | null) {
    this.metallicRoughnessLink = link('metallicRoughnessTexture', value);
  }

  /** Ambient occlusion in the red channel. */
  get occlusionTexture(): MaterialTexture | null {
    return this.occlusionLink;
  }

  set occlusionTexture(value: MaterialTexture | null) {
    this.occlusionLink = link('occlusionTexture', value);
  }

  /** A tangent space normal map. */
  get normalTexture(): MaterialTexture | null {
    return this.normalLink;
  }

  set normalTexture(value: MaterialTexture | null) {
    this.normalLink = link('normalTexture', value);
  }

  private occlusionStrengthValue = 1;

  /** How much of the occlusion map applies, from 0 to 1. The default is 1. */
  get occlusionStrength(): number {
    return this.occlusionStrengthValue;
  }

  set occlusionStrength(value: number) {
    if (!(value >= 0 && value <= 1)) {
      throw new RangeError(
        `Mesh3D.occlusionStrength needs a number from 0 to 1, such as 1. It got ${value}.`,
      );
    }
    this.occlusionStrengthValue = value;
  }

  private normalScaleValue = 1;

  /**
   * The scale of the X and Y of the normal map. The default is 1. A negative scale turns the
   * bumps in.
   */
  get normalScale(): number {
    return this.normalScaleValue;
  }

  set normalScale(value: number) {
    if (!Number.isFinite(value) || !Number.isFinite(Math.fround(value))) {
      throw new RangeError(`Mesh3D.normalScale needs a finite number, such as 1. It got ${value}.`);
    }
    this.normalScaleValue = value;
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
    this.metallicRoughnessLink = null;
    this.occlusionLink = null;
    this.normalLink = null;
    this.mapping = 'mesh';
  }

  public albedo: Color;

  public metallic: number;

  public roughness: number;

  public emissive: Color;

  public emissiveStrength: number;

  private mode: AlphaMode = 'opaque';

  get alphaMode(): AlphaMode {
    return this.mode;
  }

  set alphaMode(value: AlphaMode) {
    if (!AlphaModes.includes(value)) {
      throw new Error(
        `Mesh3D.alphaMode needs opaque, mask or blend, such as opaque. It got ${JSON.stringify(value)}.`,
      );
    }
    this.mode = value;
  }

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

  /** Shows the base colour plus the emissive colour, then fog. It receives no light or shadow. */
  public unlit: boolean;

  constructor(init?: Mesh3DOptions) {
    checkOptions('Mesh3D', init, OptionFields, "{ shape: 'sphere' }");
    const { mesh, shape } = init ?? {};
    if (mesh !== undefined && shape !== undefined) {
      throw new Error(
        `Mesh3D needs a shape or a mesh, not both, such as { mesh: 'assets/models/hero.glb#Mesh0/Primitive0' }. It got shape ${JSON.stringify(shape)} and mesh ${JSON.stringify(mesh)}.`,
      );
    }
    this.source =
      mesh === undefined
        ? { shape: checkShape(shape === undefined ? 'cube' : shape) }
        : { mesh: checkMeshPath('Mesh3D.mesh', mesh) };
    this.albedo = init?.albedo ? init.albedo.clone() : Color.White.clone();
    this.metallic = init?.metallic ?? 0.2;
    this.roughness = init?.roughness ?? 0.4;
    this.emissive = init?.emissive ? init.emissive.clone() : this.albedo.clone();
    this.emissiveStrength = init?.emissiveStrength ?? 0.0;
    this.alphaMode = init?.alphaMode === undefined ? 'opaque' : init.alphaMode;
    this.alphaCutoff = init?.alphaCutoff ?? 0.5;
    this.doubleSided = init?.doubleSided ?? false;
    this.visible = init?.visible ?? true;
    this.unlit = init?.unlit ?? false;
    this.baseColorTexture = init?.baseColorTexture ?? null;
    this.emissiveTexture = init?.emissiveTexture ?? null;
    this.textureMapping = init?.textureMapping === undefined ? 'mesh' : init.textureMapping;
    this.metallicRoughnessTexture = init?.metallicRoughnessTexture ?? null;
    this.occlusionTexture = init?.occlusionTexture ?? null;
    this.normalTexture = init?.normalTexture ?? null;
    this.occlusionStrength = init?.occlusionStrength ?? 1;
    this.normalScale = init?.normalScale ?? 1;
  }
}
