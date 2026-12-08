import { Vector3 } from '../math/Vector3';
import type { RayHit } from '../physics/RayHit';
import type { RayOptions } from '../physics/RayOptions';
import type { Entity } from '../scene/Entity';
import { physicsNumber, physicsVector3 } from '../physics/PhysicsValidation';

interface WireRayHit {
  entity: number;
  point: [number, number, number];
  normal: [number, number, number];
  distance: number;
}

type WireResponse = { Ok: WireRayHit | null } | { Err: string };

type PhysicsGlobal = typeof globalThis & { __phiPhysics?: (request: string) => string };

export function intersectRay(
  from: Vector3,
  direction: Vector3,
  maxDistance: number,
  options: RayOptions,
  findEntity: (id: number) => Entity | undefined,
): RayHit | null {
  physicsVector3(from, 'Physics.intersectRay from', 'finite');
  physicsVector3(direction, 'Physics.intersectRay direction', 'finite');
  physicsNumber(maxDistance, 'Physics.intersectRay maxDistance');
  if (direction.toArray().every((value) => Math.fround(value) === 0)) {
    throw new RangeError(
      'Physics.intersectRay needs a nonzero direction, such as (1, 0, 0). It got (0, 0, 0).',
    );
  }
  const query = (globalThis as PhysicsGlobal).__phiPhysics;
  if (!query) throw new Error('Physics.intersectRay needs an active physics script phase.');
  const result = JSON.parse(
    query(
      JSON.stringify({
        op: 'intersect_ray',
        dimension: 3,
        from: from.toArray(),
        direction: direction.toArray(),
        max_distance: maxDistance,
        mask: options.mask,
        exclude: options.exclude?.map((entity) => entity.id),
        include_sensors: options.includeSensors,
      }),
    ),
  ) as WireResponse;
  if ('Err' in result) throw new Error(result.Err);
  const hit = result.Ok;
  if (!hit) return null;
  const entity = findEntity(hit.entity);
  if (!entity) throw new Error(`Physics.intersectRay hit unknown script entity ${hit.entity}.`);
  return {
    entity,
    point: new Vector3(...hit.point),
    normal: new Vector3(...hit.normal),
    distance: hit.distance,
  };
}
