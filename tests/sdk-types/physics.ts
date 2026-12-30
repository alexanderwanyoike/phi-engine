import { Vector2, Vector3 } from 'phi-engine/math';
import {
  Body2D,
  Body3D,
  CharacterBody2D,
  CharacterBody3D,
  Collider2D,
  Collider3D,
  Physics,
  Physics2D,
} from 'phi-engine/physics';
import type { RayHit, RayHit2D } from 'phi-engine/physics';
import type { Entity, EntityBlueprint } from 'phi-engine/scene';

export function readPhysics(
  entity: Entity,
): [
  Body2D | null,
  Body3D | null,
  Collider2D | null,
  Collider3D | null,
  CharacterBody2D | null,
  CharacterBody3D | null,
] {
  const body = entity.get(Body3D);
  if (body?.kind === 'dynamic') Physics.applyImpulse(entity, new Vector3(1, 0, 0));
  return [
    entity.get(Body2D),
    body,
    entity.get(Collider2D),
    entity.get(Collider3D),
    entity.get(CharacterBody2D),
    entity.get(CharacterBody3D),
  ];
}

export function rejectWrongDimension(entity: Entity): CharacterBody2D | null {
  // @ts-expect-error A 3D character is a different engine data type.
  return entity.get(CharacterBody3D);
}

export function readVelocities2d(body: Body2D): [Vector2, number] {
  return [body.linearVelocity, body.angularVelocity];
}

export function readVelocities3d(body: Body3D): [Vector3, Vector3] {
  return [body.linearVelocity, body.angularVelocity];
}

export function rejectWrongVelocity(body: Body3D): Vector2 {
  // @ts-expect-error A 3D velocity is not a 2D velocity.
  return body.linearVelocity;
}

export function pushWithWrongVector(entity: Entity): void {
  Physics2D.applyImpulse(entity, new Vector2(1, 0));
  // @ts-expect-error A 2D impulse needs a Vector2.
  Physics2D.applyImpulse(entity, new Vector3(1, 0, 0));
}

export function pushAtHit(hit: RayHit, hit2d: RayHit2D): void {
  Physics.applyImpulse(hit.entity, new Vector3(1, 0, 0), hit.point);
  Physics2D.applyImpulse(hit2d.entity, new Vector2(1, 0), hit2d.point);
  // @ts-expect-error The point of a 3D impulse is a Vector3.
  Physics.applyImpulse(hit.entity, new Vector3(1, 0, 0), hit2d.point);
  // @ts-expect-error The point of a 2D impulse is a Vector2.
  Physics2D.applyImpulse(hit2d.entity, new Vector2(1, 0), hit.point);
}

export const crate: EntityBlueprint = {
  transform3d: {},
  body: { kind: 'dynamic', gravityScale: 1 },
  collider3d: { shape: { kind: 'box', halfExtents: new Vector3(1, 1, 1) } },
};

// @ts-expect-error Game scripts cannot attach engine services.
export type EngineAttach = typeof Physics.attach;

export function replaceColliderValues(): void {
  const collider = new Collider3D();
  const polygon = new Collider2D();
  // @ts-expect-error Replace the offset to validate it before storing it.
  collider.offset.x = 2;
  if (collider.shape.kind === 'sphere') {
    // @ts-expect-error Replace the shape to validate its dimensions.
    collider.shape.radius = 2;
    collider.shape = { kind: 'sphere', radius: 2 };
  }
  if (polygon.shape.kind === 'polygon') {
    // @ts-expect-error Replace the polygon to check that it stays convex.
    polygon.shape.points[0].x = 3;
  }
  const offset = collider.offset.clone();
  offset.x = 2;
  collider.offset = offset;
}
