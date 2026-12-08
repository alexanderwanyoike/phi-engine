import { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import type { SlideCollision3D } from '../physics/SlideCollision3D';
import { physicsNumber, physicsVector3 } from '../physics/PhysicsValidation';

export interface CharacterMovement {
  position: Vector3;
  velocity: Vector3;
  floorNormal: Vector3 | null;
  wallNormal: Vector3 | null;
  onCeiling: boolean;
  collisions: SlideCollision3D[];
}

interface WireCollision {
  entity: number;
  point: [number, number, number];
  normal: [number, number, number];
}

interface WireMovement {
  position: [number, number, number];
  velocity: [number, number, number];
  floor_normal: [number, number, number] | null;
  wall_normal: [number, number, number] | null;
  on_ceiling: boolean;
  collisions: WireCollision[];
}

type WireResponse = { Ok: WireMovement } | { Err: string };
type PhysicsGlobal = typeof globalThis & { __phiPhysics?: (request: string) => string };

export function moveCharacter(
  entity: Entity,
  velocity: Vector3,
  safeMargin: number,
  floorMaxAngle: number,
  findEntity: (id: number) => Entity | undefined,
): CharacterMovement {
  const call = 'CharacterBody3D.moveAndSlide';
  physicsVector3(entity.transform3d.position, `${call} position`, 'finite');
  physicsVector3(velocity, `${call} velocity`, 'finite');
  physicsNumber(safeMargin, `${call} safeMargin`, 'positive');
  const query = (globalThis as PhysicsGlobal).__phiPhysics;
  if (!query) throw new Error(`${call} needs an active physics script phase.`);
  const response = JSON.parse(
    query(
      JSON.stringify({
        op: 'move_and_slide',
        entity: entity.id,
        position: entity.transform3d.position.toArray(),
        rotation: entity.transform3d.rotation.toArray(),
        velocity: velocity.toArray(),
        safe_margin: safeMargin,
        floor_max_angle: floorMaxAngle,
      }),
    ),
  ) as WireResponse;
  if ('Err' in response) throw new Error(response.Err);
  const output = response.Ok;
  return {
    position: new Vector3(...output.position),
    velocity: new Vector3(...output.velocity),
    floorNormal: output.floor_normal ? new Vector3(...output.floor_normal) : null,
    wallNormal: output.wall_normal ? new Vector3(...output.wall_normal) : null,
    onCeiling: output.on_ceiling,
    collisions: output.collisions.map((hit) => {
      const other = findEntity(hit.entity);
      if (!other) throw new Error(`${call} hit unknown script entity ${hit.entity}.`);
      return {
        entity: other,
        point: new Vector3(...hit.point),
        normal: new Vector3(...hit.normal),
      };
    }),
  };
}
