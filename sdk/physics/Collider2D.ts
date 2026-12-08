import { Vector2 } from '../math/Vector2';
import type { LayerName } from './LayerName';
import type { ColliderOptions } from './ColliderOptions';
import type { ColliderShape2D } from './ColliderShape2D';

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

  public shape: ColliderShape2D;

  public offset: Vector2;

  public sensor: boolean;

  public friction: number;

  public restitution: number;

  public density: number;

  public layers: LayerName[];

  public mask: LayerName[] | null;

  public contactEvents: boolean;

  constructor(init?: Collider2DOptions) {
    this.shape = init?.shape
      ? copyShape(init.shape)
      : { kind: 'rectangle', halfExtents: new Vector2(0.5, 0.5) };
    this.offset = init?.offset?.clone() ?? Vector2.Zero.clone();
    this.sensor = init?.sensor ?? false;
    this.friction = init?.friction ?? 0.5;
    this.restitution = init?.restitution ?? 0;
    this.density = init?.density ?? 1;
    this.layers = [...(init?.layers ?? [])];
    this.mask = init?.mask == null ? null : [...init.mask];
    this.contactEvents = init?.contactEvents ?? false;
  }
}
