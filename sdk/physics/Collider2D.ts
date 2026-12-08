import { Vector2 } from '../math/Vector2';
import type { LayerName } from './LayerName';
import type { ColliderOptions } from './ColliderOptions';
import type { ColliderShape2D } from './ColliderShape2D';
import { checkShape2D } from './ColliderShapeValidation';
import { physicsNumber, physicsVector2 } from './PhysicsValidation';

export interface Collider2DOptions extends ColliderOptions {
  shape?: ColliderShape2D;
  offset?: Vector2;
}

function copyShape(shape: ColliderShape2D): ColliderShape2D {
  if (shape.kind === 'rectangle')
    return { kind: 'rectangle', halfExtents: shape.halfExtents.clone() };
  if (shape.kind === 'polygon')
    return { kind: 'polygon', points: shape.points.map((point) => point.clone()) };
  return { ...shape };
}

/** The collision shape and its interaction settings. */
export class Collider2D {
  declare private readonly engineDataBrand: void;

  #shape: ColliderShape2D = { kind: 'rectangle', halfExtents: new Vector2(0.5, 0.5) };

  get shape(): ColliderShape2D {
    return this.#shape;
  }

  set shape(value: ColliderShape2D) {
    checkShape2D(value);
    this.#shape = copyShape(value);
  }

  #offset = Vector2.Zero.clone();

  get offset(): Vector2 {
    return this.#offset;
  }

  set offset(value: Vector2) {
    physicsVector2(value, 'Collider2D.offset', 'finite');
    this.#offset = value.clone();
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

  public contactEvents: boolean;

  constructor(init?: Collider2DOptions) {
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
