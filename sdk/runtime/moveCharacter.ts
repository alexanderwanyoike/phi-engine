import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import type { Entity } from '../scene/Entity';
import type { CharacterSpace } from './CharacterSpace';
import { writeCharacter } from './PhysicsWire';
import { callPhysics } from './callPhysics';

/** A surface that the character hit in its last move, in the vectors of its dimension. */
export interface SlideHit<Vector> {
  readonly entity: Entity;
  readonly point: Vector;
  readonly normal: Vector;
}

export interface CharacterMovement<Vector> {
  position: Vector;
  velocity: Vector;
  floorNormal: Vector | null;
  wallNormal: Vector | null;
  onCeiling: boolean;
  collisions: SlideHit<Vector>[];
}

interface WireCollision<Numbers> {
  entity: number;
  point: Numbers;
  normal: Numbers;
}

interface WireMovement<Numbers> {
  position: Numbers;
  velocity: Numbers;
  floor_normal: Numbers | null;
  wall_normal: Numbers | null;
  on_ceiling: boolean;
  collisions: WireCollision<Numbers>[];
}

export function moveCharacter<Vector, Numbers extends readonly number[]>(
  space: CharacterSpace<Vector, Numbers>,
  entity: Entity,
  velocity: Vector,
  settings: Required<CharacterBodyOptions>,
  findEntity: (id: number) => Entity | undefined,
): CharacterMovement<Vector> {
  const { call } = space;
  const { position } = space.transform(entity);
  space.checkVector(position, `${call} position`);
  space.checkVector(velocity, `${call} velocity`);
  const output = callPhysics<WireMovement<Numbers>>(call, space.dimension, {
    op: 'move_and_slide',
    entity: entity.id,
    position: space.numbersOf(position),
    rotation: space.rotation(entity),
    velocity: space.numbersOf(velocity),
    settings: writeCharacter(settings),
  });
  const normal = (numbers: Numbers | null) => (numbers ? space.vectorOf(numbers) : null);
  return {
    position: space.vectorOf(output.position),
    velocity: space.vectorOf(output.velocity),
    floorNormal: normal(output.floor_normal),
    wallNormal: normal(output.wall_normal),
    onCeiling: output.on_ceiling,
    collisions: output.collisions.map((hit) => {
      const other = findEntity(hit.entity);
      if (!other) throw new Error(`${call} hit unknown script entity ${hit.entity}.`);
      return {
        entity: other,
        point: space.vectorOf(hit.point),
        normal: space.vectorOf(hit.normal),
      };
    }),
  };
}
