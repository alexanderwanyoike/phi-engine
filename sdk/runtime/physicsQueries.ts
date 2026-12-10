import { Vector3 } from '../math/Vector3';
import type { RayHit } from '../physics/RayHit';
import type { ShapeHit } from '../physics/ShapeHit';
import type { RayOptions } from '../physics/RayOptions';
import type { Entity } from '../scene/Entity';
import type { ColliderShape3D } from '../physics/ColliderShape3D';
import { checkShape3D } from '../physics/ColliderShapeValidation';
import { physicsNumber, physicsVector3 } from '../physics/PhysicsValidation';
import { writeShape3D } from './PhysicsWire';

import { callPhysics } from './callPhysics';

interface WireHit {
  entity: number;
  point: [number, number, number];
  normal: [number, number, number];
  distance: number;
}

type FindEntity = (id: number) => Entity | undefined;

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

type NativeRayFn = (
  fx: number,
  fy: number,
  fz: number,
  dx: number,
  dy: number,
  dz: number,
  maxDistance: number,
  includeSensors: number,
) => number[] | null;

export function intersectRay(
  from: Vector3,
  direction: Vector3,
  maxDistance: number,
  options: RayOptions,
  findEntity: FindEntity,
): RayHit | null {
  const call = 'Physics.intersectRay';
  const nativeRay = (globalThis as { __phiRayNative?: NativeRayFn }).__phiRayNative;
  if (
    nativeRay &&
    options.mask === undefined &&
    (!options.exclude || options.exclude.length === 0)
  ) {
    physicsVector3(from, `${call} from`, 'finite');
    physicsVector3(direction, `${call} direction`, 'finite');
    physicsNumber(maxDistance, `${call} maxDistance`);
    if (
      Math.fround(direction.x) === 0 &&
      Math.fround(direction.y) === 0 &&
      Math.fround(direction.z) === 0
    ) {
      throw new RangeError(
        `${call} needs a nonzero direction, such as (1, 0, 0). It got (0, 0, 0).`,
      );
    }
    let raw: number[] | null;
    try {
      raw = nativeRay(
        from.x,
        from.y,
        from.z,
        direction.x,
        direction.y,
        direction.z,
        maxDistance,
        options.includeSensors ? 1 : 0,
      );
    } catch (error) {
      throw new Error(typeof error === 'string' ? error : String(error));
    }
    if (!raw) return null;
    return {
      entity: requireEntity(call, raw[0], findEntity),
      point: new Vector3(raw[1], raw[2], raw[3]),
      normal: new Vector3(raw[4], raw[5], raw[6]),
      distance: raw[7],
    };
  }
  const hit = callPhysics<WireHit | null>(call, {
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
  const hit = callPhysics<WireHit | null>(call, {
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
  const hits = callPhysics<number[]>(call, {
    op: 'intersect_shape',
    dimension: 3,
    shape: writeShape3D(shape),
    position: position.toArray(),
    options: wireOptions(options),
  });
  return hits.map((id) => requireEntity(call, id, findEntity));
}
