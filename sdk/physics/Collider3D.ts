import { Vector3 } from '../math/Vector3';
import type { LayerName } from './LayerName';
import type { ColliderOptions } from './ColliderOptions';
import type { ColliderShape3D } from './ColliderShape3D';
import { checkShape3D } from './ColliderShapeValidation';
import { physicsNumber, physicsVector3 } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';

export interface Collider3DOptions extends ColliderOptions {
  shape?: ColliderShape3D;
  offset?: Readonly<Vector3>;
}

export const collider3dOptionFields = Object.keys({
  sensor: true,
  friction: true,
  restitution: true,
  density: true,
  contactEvents: true,
  layers: true,
  mask: true,
  shape: true,
  offset: true,
} satisfies Record<keyof Collider3DOptions, true>) as (keyof Collider3DOptions)[];

function copyShape(shape: ColliderShape3D): ColliderShape3D {
  if (shape.kind === 'box')
    return Object.freeze({ kind: 'box', halfExtents: Object.freeze(shape.halfExtents.clone()) });
  return Object.freeze({ ...shape });
}

/** The collision shape and its interaction settings. */
export class Collider3D {
  declare private readonly engineDataBrand: void;

  #shape: ColliderShape3D = copyShape({ kind: 'box', halfExtents: new Vector3(0.5, 0.5, 0.5) });

  get shape(): ColliderShape3D {
    return this.#shape;
  }

  set shape(value: ColliderShape3D) {
    checkShape3D(value);
    this.#shape = copyShape(value);
  }

  #offset = Object.freeze(Vector3.Zero.clone());

  get offset(): Readonly<Vector3> {
    return this.#offset;
  }

  set offset(value: Readonly<Vector3>) {
    physicsVector3(value, 'Collider3D.offset', 'finite');
    this.#offset = Object.freeze(value.clone());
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

  /** Calls the contact hooks when this collider touches another solid collider. */
  public contactEvents: boolean;

  constructor(init?: Collider3DOptions) {
    checkOptions('Collider3D', init, collider3dOptionFields, '{ sensor: true }');
    if (init?.shape) this.shape = init.shape;
    if (init?.offset) this.offset = init.offset;
    this.sensor = init?.sensor ?? false;
    this.friction = init?.friction ?? this.#friction;
    this.restitution = init?.restitution ?? this.#restitution;
    this.density = init?.density ?? this.#density;
    this.layers = [...(init?.layers ?? [])];
    this.mask = init?.mask == null ? null : [...init.mask];
    this.contactEvents = init?.contactEvents ?? false;
  }
}
