import { Vector3 } from '../math/Vector3';
import { CharacterBody3D } from '../physics/CharacterBody3D';
import { engineData } from './internal';
import type { InterpolationSpace } from './InterpolationSpace';

export const interpolationSpace3d: InterpolationSpace<Vector3, [number, number, number]> = {
  hasMovingBody(entity) {
    const { body, characterBody, collider2d, collider3d } = entity[engineData];
    if (collider2d || (!entity.hasTransform3d && !collider3d)) return false;
    return (body !== null && body.kind !== 'static') || characterBody instanceof CharacterBody3D;
  },
  hasPendingPosition: (sync, entity) => sync.hasPendingPosition3d(entity),
  positionOf: (entity) => entity.transform3d.position,
  numbersOf: (position) => position.toArray(),
  makePosition: (axis) => new Vector3(axis(0), axis(1), axis(2)),
};
