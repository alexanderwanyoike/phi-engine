import { Vector3 } from '../math/Vector3';
import type { LayerName } from './LayerName';
import type { ColliderOptions } from './ColliderOptions';
import type { ColliderShape3D } from './ColliderShape3D';
import { checkShape3D } from './ColliderShapeValidation';
import { physicsNumber, physicsVector3 } from './PhysicsValidation';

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

  #shape: ColliderShape3D = { kind: 'box', halfExtents: new Vector3(0.5, 0.5, 0.5) };

  get shape(): ColliderShape3D {
    return this.#shape;
  }

  set shape(value: ColliderShape3D) {
    checkShape3D(value);
    this.#shape = copyShape(value);
  }

  #offset = Vector3.Zero.clone();

  get offset(): Vector3 {
    return this.#offset;
  }

  set offset(value: Vector3) {
    physicsVector3(value, 'Collider3D.offset', 'finite');
    this.#offset = value.clone();
  }

  public sensor: boolean;

  #friction = 0.5;

  get friction(): number {
    return this.#friction;
  }

  set friction(value: number) {
    this.#friction = physicsNumber(value, 'Collider3D.friction');
  }

  #restitution = 0;

  get restitution(): number {
    return this.#restitution;
  }

  set restitution(value: number) {
    this.#restitution = physicsNumber(value, 'Collider3D.restitution');
  }

  #density = 1;

  get density(): number {
    return this.#density;
  }

  set density(value: number) {
    this.#density = physicsNumber(value, 'Collider3D.density');
  }

  public layers: LayerName[];

  public mask: LayerName[] | null;

  public contactEvents: boolean;

  constructor(init?: Collider3DOptions) {
    if (init?.shape) this.shape = init.shape;
    if (init?.offset) this.offset = init.offset;
    this.sensor = init?.sensor ?? false;
    this.friction = init?.friction ?? 0.5;
    this.restitution = init?.restitution ?? 0;
    this.density = init?.density ?? 1;
    this.layers = [...(init?.layers ?? [])];
    this.mask = init?.mask == null ? null : [...init.mask];
    this.contactEvents = init?.contactEvents ?? false;
  }
}
