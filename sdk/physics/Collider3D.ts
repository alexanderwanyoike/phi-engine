import { Vector3 } from '../math/Vector3';
import type { LayerName } from './LayerName';
import type { ColliderOptions } from './ColliderOptions';
import type { ColliderShape3D } from './ColliderShape3D';

export interface Collider3DOptions extends ColliderOptions {
  shape?: ColliderShape3D;
  offset?: Vector3;
}

function copyShape(shape: ColliderShape3D): ColliderShape3D {
  if (shape.kind === 'box') return { kind: 'box', halfExtents: shape.halfExtents.clone() };
  return { ...shape };
}

/** The collision shape and its interaction settings. */
export class Collider3D {
  declare private readonly engineDataBrand: void;

  public shape: ColliderShape3D;

  public offset: Vector3;

  public sensor: boolean;

  public friction: number;

  public restitution: number;

  public density: number;

  public layers: LayerName[];

  public mask: LayerName[] | null;

  public contactEvents: boolean;

  constructor(init?: Collider3DOptions) {
    this.shape = init?.shape
      ? copyShape(init.shape)
      : { kind: 'box', halfExtents: new Vector3(0.5, 0.5, 0.5) };
    this.offset = init?.offset?.clone() ?? Vector3.Zero.clone();
    this.sensor = init?.sensor ?? false;
    this.friction = init?.friction ?? 0.5;
    this.restitution = init?.restitution ?? 0;
    this.density = init?.density ?? 1;
    this.layers = [...(init?.layers ?? [])];
    this.mask = init?.mask == null ? null : [...init.mask];
    this.contactEvents = init?.contactEvents ?? false;
  }
}
