import { Vector2 } from '../math/Vector2';
import { CharacterBody2D } from '../physics/CharacterBody2D';
import { isIn2dPhysics } from './bodyClass';
import { engineData } from './internal';
import type { InterpolationSpace } from './InterpolationSpace';

export const interpolationSpace2d: InterpolationSpace<Vector2, [number, number]> = {
  hasMovingBody(entity) {
    if (!isIn2dPhysics(entity)) return false;
    const { body, characterBody } = entity[engineData];
    return (body !== null && body.kind !== 'static') || characterBody instanceof CharacterBody2D;
  },
  hasPendingPosition: (sync, entity) => sync.hasPendingPosition2d(entity),
  positionOf: (entity) => entity.transform2d.position,
  numbersOf: (position) => [position.x, position.y],
  makePosition: (axis) => new Vector2(axis(0), axis(1)),
};
