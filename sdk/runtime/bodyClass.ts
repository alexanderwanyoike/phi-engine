import { Body2D } from '../physics/Body2D';
import { Body3D } from '../physics/Body3D';
import type { BodyOptions } from '../physics/BodyOptions';
import { engineData } from './internal';
import type { RuntimeEntity } from './RuntimeEntity';

/** This is the rule of `physics_dimension` in `phi_scene`, for an entity that has a body. */
export function isIn2dPhysics(entity: RuntimeEntity): boolean {
  const { hasTransform2d, hasTransform3d } = entity;
  const { collider2d, collider3d } = entity[engineData];
  if (collider3d) return false;
  return collider2d ? hasTransform2d || !hasTransform3d : hasTransform2d && !hasTransform3d;
}

function bodyClassOf(entity: RuntimeEntity): typeof Body2D | typeof Body3D {
  return isIn2dPhysics(entity) ? Body2D : Body3D;
}

/** Makes the body of an entity that has its transforms and its collider. */
export function makeBody(entity: RuntimeEntity, options: BodyOptions): Body2D | Body3D {
  const BodyClass = bodyClassOf(entity);
  return new BodyClass(options);
}

/** Gives the entity a body of the other class when its dimension is new. */
export function matchBodyClass(entity: RuntimeEntity): void {
  const data = entity[engineData];
  if (data.body && !(data.body instanceof bodyClassOf(entity))) {
    data.body = makeBody(entity, data.body);
  }
}
