import type { CharacterBodyOptions } from '../physics/CharacterBodyOptions';
import { Vector3 } from '../math/Vector3';
import type { Entity } from '../scene/Entity';
import type { SlideCollision3D } from '../physics/SlideCollision3D';
import { physicsVector3 } from '../physics/PhysicsValidation';
import { writeCharacter } from './PhysicsWire';
import { callPhysics } from './callPhysics';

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

export function moveCharacter(
  entity: Entity,
  velocity: Vector3,
  settings: Required<CharacterBodyOptions>,
  findEntity: (id: number) => Entity | undefined,
): CharacterMovement {
  const call = 'CharacterBody3D.moveAndSlide';
  physicsVector3(entity.transform3d.position, `${call} position`, 'finite');
  physicsVector3(velocity, `${call} velocity`, 'finite');
  const output = callPhysics<WireMovement>(call, '3d', {
    op: 'move_and_slide',
    entity: entity.id,
    position: entity.transform3d.position.toArray(),
    rotation: entity.transform3d.rotation.toArray(),
    velocity: velocity.toArray(),
    settings: writeCharacter(settings),
  });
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
