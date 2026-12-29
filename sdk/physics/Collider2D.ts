import { Vector2 } from '../math/Vector2';
import type { LayerName } from './LayerName';
import type { ColliderOptions } from './ColliderOptions';
import type { ColliderShape2D } from './ColliderShape2D';
import { checkShape2D } from './ColliderShapeValidation';
import { physicsNumber, physicsVector2 } from './PhysicsValidation';
import { checkOptions } from '../runtime/checkOptions';

export interface Collider2DOptions extends ColliderOptions {
  shape?: ColliderShape2D;
  offset?: Readonly<Vector2>;
}

export const collider2dOptionFields = Object.keys({
  sensor: true,
  friction: true,
  restitution: true,
  density: true,
  contactEvents: true,
  layers: true,
  mask: true,
  shape: true,
  offset: true,
} satisfies Record<keyof Collider2DOptions, true>) as (keyof Collider2DOptions)[];

function copyShape(shape: ColliderShape2D): ColliderShape2D {
  if (shape.kind === 'rectangle')
    return Object.freeze({
      kind: 'rectangle',
      halfExtents: Object.freeze(shape.halfExtents.clone()),
    });
  if (shape.kind === 'polygon')
    return Object.freeze({
      kind: 'polygon',
      points: Object.freeze(shape.points.map((point) => Object.freeze(point.clone()))),
    });
  return Object.freeze({ ...shape });
}

/** The collision shape and its interaction settings. */
export class Collider2D {
  declare private readonly engineDataBrand: void;

  #shape: ColliderShape2D = copyShape({ kind: 'rectangle', halfExtents: new Vector2(1, 1) });

  get shape(): ColliderShape2D {
    return this.#shape;
  }

  set shape(value: ColliderShape2D) {
    checkShape2D(value);
    this.#shape = copyShape(value);
  }

  #offset = Object.freeze(Vector2.Zero.clone());

  get offset(): Readonly<Vector2> {
    return this.#offset;
  }

  set offset(value: Readonly<Vector2>) {
    physicsVector2(value, 'Collider2D.offset', 'finite');
    this.#offset = Object.freeze(value.clone());
  }

  public sensor: boolean;

  #friction = 0.5;

  get friction(): number {
    return this.#friction;
  }

  set friction(value: number) {
    this.#friction = physicsNumber(value, 'Collider2D.friction');
  }

  #restitution = 0;

  get restitution(): number {
    return this.#restitution;
  }

  set restitution(value: number) {
    this.#restitution = physicsNumber(value, 'Collider2D.restitution');
  }

  #density = 1;

  get density(): number {
    return this.#density;
  }

  set density(value: number) {
    this.#density = physicsNumber(value, 'Collider2D.density');
  }

  public layers: LayerName[];

  public mask: LayerName[] | null;

  /** Calls the contact hooks when this collider touches another solid collider. */
  public contactEvents: boolean;

  constructor(init?: Collider2DOptions) {
    checkOptions('Collider2D', init, collider2dOptionFields, '{ sensor: true }');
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
