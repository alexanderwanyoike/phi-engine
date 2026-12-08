import { Vector3 } from '../math/Vector3';
import type { RayHit } from '../physics/RayHit';
import type { ShapeHit } from '../physics/ShapeHit';
import type { RayOptions } from '../physics/RayOptions';
import type { Entity } from '../scene/Entity';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import { checkShape3D } from '../physics/ColliderShapeValidation';
import { physicsNumber, physicsVector3 } from '../physics/PhysicsValidation';
import { writeShape3D } from './PhysicsWire';

interface WireHit {
  entity: number;
  point: [number, number, number];
  normal: [number, number, number];
  distance: number;
}

type WireResponse<T> = { Ok: T } | { Err: string };
type PhysicsGlobal = typeof globalThis & { __phiPhysics?: (request: string) => string };
type FindEntity = (id: number) => Entity | undefined;

function query<T>(call: string, request: object): T {
  const run = (globalThis as PhysicsGlobal).__phiPhysics;
  if (!run) throw new Error(`${call} needs an active physics script phase.`);
  const result = JSON.parse(run(JSON.stringify(request))) as WireResponse<T>;
  if ('Err' in result) throw new Error(result.Err);
  return result.Ok;
}

function wireOptions(options: RayOptions) {
  return {
    mask: options.mask,
    exclude: options.exclude?.map((entity) => entity.id),
    include_sensors: options.includeSensors,
  };
}

function requireEntity(call: string, id: number, findEntity: FindEntity): Entity {
  const entity = findEntity(id);
  if (!entity) throw new Error(`${call} hit unknown script entity ${id}.`);
  return entity;
}

function readHit(call: string, hit: WireHit | null, findEntity: FindEntity): RayHit | null {
  if (!hit) return null;
  return {
    entity: requireEntity(call, hit.entity, findEntity),
    point: new Vector3(...hit.point),
    normal: new Vector3(...hit.normal),
    distance: hit.distance,
  };
}

function castInput(
  call: string,
  from: Vector3,
  direction: Vector3,
  maxDistance: number,
  options: RayOptions,
) {
  physicsVector3(from, `${call} from`, 'finite');
  physicsVector3(direction, `${call} direction`, 'finite');
  physicsNumber(maxDistance, `${call} maxDistance`);
  if (direction.toArray().every((value) => Math.fround(value) === 0)) {
    throw new RangeError(`${call} needs a nonzero direction, such as (1, 0, 0). It got (0, 0, 0).`);
  }
  return {
    dimension: 3,
    from: from.toArray(),
    direction: direction.toArray(),
    max_distance: maxDistance,
    options: wireOptions(options),
  };
}

export function intersectRay(
  from: Vector3,
  direction: Vector3,
  maxDistance: number,
  options: RayOptions,
  findEntity: FindEntity,
): RayHit | null {
  const call = 'Physics.intersectRay';
  const hit = query<WireHit | null>(call, {
    op: 'intersect_ray',
    ...castInput(call, from, direction, maxDistance, options),
  });
  return readHit(call, hit, findEntity);
}

export function castShape(
  shape: ColliderShape3D,
  from: Vector3,
  direction: Vector3,
  maxDistance: number,
  options: RayOptions,
  findEntity: FindEntity,
): ShapeHit | null {
  const call = 'Physics.castShape';
  checkShape3D(shape, `${call} shape`);
  const hit = query<WireHit | null>(call, {
    op: 'cast_shape',
    shape: writeShape3D(shape),
    ...castInput(call, from, direction, maxDistance, options),
  });
  return readHit(call, hit, findEntity);
}

export function intersectShape(
  shape: ColliderShape3D,
  position: Vector3,
  options: RayOptions,
  findEntity: FindEntity,
): Entity[] {
  const call = 'Physics.intersectShape';
  checkShape3D(shape, `${call} shape`);
  physicsVector3(position, `${call} position`, 'finite');
  const hits = query<number[]>(call, {
    op: 'intersect_shape',
    dimension: 3,
    shape: writeShape3D(shape),
    position: position.toArray(),
    options: wireOptions(options),
  });
  return hits.map((id) => requireEntity(call, id, findEntity));
}
