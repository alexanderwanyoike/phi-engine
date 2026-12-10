import type { MeshPath } from '../assets/MeshPath';
import { Color } from '../math/Color';
import { MeshSource, type MeshSourceWire } from '../runtime/MeshSource';
import {
  bindDataOwner,
  DATA_MESH,
  markDataDirty,
  rawColor,
  rawEmissive,
  watchEntityData,
} from '../runtime/internal';

interface DataOwner {
  [markDataDirty](mask: number): void;
  [watchEntityData](): void;
}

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

  #owner: DataOwner | null = null;

  private source: MeshSourceWire;

  get shape(): MeshShape3D | null {
    return 'shape' in this.source ? this.source.shape : null;
  }

  set shape(value: MeshShape3D) {
    if (!('shape' in this.source) || this.source.shape !== value) {
      this.source = { shape: value };
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get mesh(): MeshPath | null {
    return 'mesh' in this.source ? (this.source.mesh as MeshPath) : null;
  }

  set mesh(value: MeshPath) {
    if (!('mesh' in this.source) || this.source.mesh !== value) {
      this.source = { mesh: value };
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  /** @internal */
  get [MeshSource](): MeshSourceWire {
    return this.source;
  }

  /** @internal */
  set [MeshSource](value: MeshSourceWire) {
    this.source = value;
  }

  [bindDataOwner](owner: DataOwner | null): void {
    this.#owner = owner;
  }

  get [rawColor](): Color {
    return this.#albedo;
  }

  get [rawEmissive](): Color {
    return this.#emissive;
  }

  #albedo: Color;

  #metallic: number;

  #roughness: number;

  #emissive: Color;

  #emissiveStrength: number;

  #alphaMode: AlphaMode;

  private cutoff = 0.5;

  #doubleSided: boolean;

  #visible: boolean;

  get albedo(): Color {
    this.#owner?.[watchEntityData]();
    return this.#albedo;
  }

  set albedo(value: Color) {
    const prev = this.#albedo;
    this.#albedo = value;
    if (
      !value ||
      !prev ||
      value.r !== prev.r ||
      value.g !== prev.g ||
      value.b !== prev.b ||
      value.a !== prev.a
    ) {
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get metallic(): number {
    return this.#metallic;
  }

  set metallic(value: number) {
    if (value !== this.#metallic) {
      this.#metallic = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get roughness(): number {
    return this.#roughness;
  }

  set roughness(value: number) {
    if (value !== this.#roughness) {
      this.#roughness = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get emissive(): Color {
    this.#owner?.[watchEntityData]();
    return this.#emissive;
  }

  set emissive(value: Color) {
    const prev = this.#emissive;
    this.#emissive = value;
    if (
      !value ||
      !prev ||
      value.r !== prev.r ||
      value.g !== prev.g ||
      value.b !== prev.b ||
      value.a !== prev.a
    ) {
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get emissiveStrength(): number {
    return this.#emissiveStrength;
  }

  set emissiveStrength(value: number) {
    if (value !== this.#emissiveStrength) {
      this.#emissiveStrength = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get alphaMode(): AlphaMode {
    return this.#alphaMode;
  }

  set alphaMode(value: AlphaMode) {
    if (value !== this.#alphaMode) {
      this.#alphaMode = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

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
    if (value !== this.cutoff) {
      this.cutoff = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get doubleSided(): boolean {
    return this.#doubleSided;
  }

  set doubleSided(value: boolean) {
    if (value !== this.#doubleSided) {
      this.#doubleSided = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  get visible(): boolean {
    return this.#visible;
  }

  set visible(value: boolean) {
    if (value !== this.#visible) {
      this.#visible = value;
      this.#owner?.[markDataDirty](DATA_MESH);
    }
  }

  constructor(init?: Mesh3DOptions) {
    const { mesh, shape = 'cube' } = init ?? {};
    this.source = mesh === undefined ? { shape } : { mesh };
    this.#albedo = init?.albedo ? init.albedo.clone() : Color.White.clone();
    this.#metallic = init?.metallic ?? 0.2;
    this.#roughness = init?.roughness ?? 0.4;
    this.#emissive = init?.emissive ? init.emissive.clone() : this.#albedo.clone();
    this.#emissiveStrength = init?.emissiveStrength ?? 0.0;
    this.#alphaMode = init?.alphaMode ?? 'opaque';
    this.alphaCutoff = init?.alphaCutoff ?? 0.5;
    this.#doubleSided = init?.doubleSided ?? false;
    this.#visible = init?.visible ?? true;
  }
}
