import { physicsNumber } from '../physics/PhysicsValidation';
import type { RayOptions } from '../physics/RayOptions';
import type { Entity } from '../scene/Entity';
import { callPhysics } from './callPhysics';
import type { QuerySpace } from './QuerySpace';
import { validateRayOptions } from './validateRayOptions';

interface WireHit<Numbers> {
  entity: number;
  point: Numbers;
  normal: Numbers;
  distance: number;
}

interface Hit<Vector> {
  entity: Entity;
  point: Vector;
  normal: Vector;
  distance: number;
}

interface QueryScene {
  readonly collisionLayers: readonly string[];
  findQueryEntity(id: number): Entity | undefined;
}

function wireOptions(options: RayOptions) {
  return {
    mask: options.mask,
    exclude: options.exclude?.map((entity) => entity.id),
    include_sensors: options.includeSensors,
  };
}

/** The ray and shape queries in the physics world of one dimension. */
export class PhysicsQueries<Vector, Numbers extends readonly number[], Shape> {
  constructor(
    private readonly scene: QueryScene,
    private readonly space: QuerySpace<Vector, Numbers, Shape>,
  ) {}

  intersectRay(
    from: Vector,
    direction: Vector,
    maxDistance: number,
    options: RayOptions,
  ): Hit<Vector> | null {
    const call = `${this.space.service}.intersectRay`;
    validateRayOptions(options, this.scene.collisionLayers, call);
    const hit = this.send<WireHit<Numbers> | null>(call, {
      op: 'intersect_ray',
      ...this.castInput(call, from, direction, maxDistance, options),
    });
    return this.readHit(call, hit);
  }

  castShape(
    shape: Shape,
    from: Vector,
    direction: Vector,
    maxDistance: number,
    options: RayOptions,
  ): Hit<Vector> | null {
    const call = `${this.space.service}.castShape`;
    validateRayOptions(options, this.scene.collisionLayers, call);
    this.space.checkShape(shape, `${call} shape`);
    const hit = this.send<WireHit<Numbers> | null>(call, {
      op: 'cast_shape',
      shape: this.space.writeShape(shape),
      ...this.castInput(call, from, direction, maxDistance, options),
    });
    return this.readHit(call, hit);
  }

  intersectShape(shape: Shape, position: Vector, options: RayOptions): Entity[] {
    const call = `${this.space.service}.intersectShape`;
    validateRayOptions(options, this.scene.collisionLayers, call);
    this.space.checkShape(shape, `${call} shape`);
    this.space.checkVector(position, `${call} position`);
    const hits = this.send<number[]>(call, {
      op: 'intersect_shape',
      shape: this.space.writeShape(shape),
      position: this.space.numbersOf(position),
      options: wireOptions(options),
    });
    return hits.map((id) => this.requireEntity(call, id));
  }

  private send<Answer>(call: string, request: object): Answer {
    return callPhysics<Answer>(call, this.space.dimension, request);
  }

  private castInput(
    call: string,
    from: Vector,
    direction: Vector,
    maxDistance: number,
    options: RayOptions,
  ) {
    this.space.checkVector(from, `${call} from`);
    this.space.checkVector(direction, `${call} direction`);
    physicsNumber(maxDistance, `${call} maxDistance`);
    const numbers = this.space.numbersOf(direction);
    if (numbers.every((value) => Math.fround(value) === 0)) {
      throw new RangeError(
        `${call} needs a nonzero direction, such as ${this.space.directionExample}. It got (${numbers.map(() => 0).join(', ')}).`,
      );
    }
    return {
      from: this.space.numbersOf(from),
      direction: numbers,
      max_distance: maxDistance,
      options: wireOptions(options),
    };
  }

  private readHit(call: string, hit: WireHit<Numbers> | null): Hit<Vector> | null {
    if (!hit) return null;
    return {
      entity: this.requireEntity(call, hit.entity),
      point: this.space.vectorOf(hit.point),
      normal: this.space.vectorOf(hit.normal),
      distance: hit.distance,
    };
  }

  private requireEntity(call: string, id: number): Entity {
    const entity = this.scene.findQueryEntity(id);
    if (!entity) throw new Error(`${call} hit unknown script entity ${id}.`);
    return entity;
  }
}
