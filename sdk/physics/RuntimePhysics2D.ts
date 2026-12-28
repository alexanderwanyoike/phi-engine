import type { Vector2 } from '../math/Vector2';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from '../scene/Entity';
import { Body3D } from './Body3D';
import { CharacterBody3D } from './CharacterBody3D';
import { checkImpulse } from './checkImpulse';
import type { ColliderShape2D } from './ColliderShape2D';
import type { Physics2DService } from './Physics2DService';
import type { RayHit2D } from './RayHit2D';
import type { RayOptions } from './RayOptions';
import type { ShapeHit2D } from './ShapeHit2D';
import { wrongDimensionError } from './wrongDimensionError';

export class RuntimePhysics2D implements Physics2DService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  intersectRay(
    from: Vector2,
    direction: Vector2,
    maxDistance: number,
    options: RayOptions = {},
  ): RayHit2D | null {
    if (!this.bus) throw new Error('Physics2D.intersectRay needs an active physics script phase.');
    return this.bus.queries2d.intersectRay(from, direction, maxDistance, options);
  }

  castShape(
    shape: ColliderShape2D,
    from: Vector2,
    direction: Vector2,
    maxDistance: number,
    options: RayOptions = {},
  ): ShapeHit2D | null {
    if (!this.bus) throw new Error('Physics2D.castShape needs an active physics script phase.');
    return this.bus.queries2d.castShape(shape, from, direction, maxDistance, options);
  }

  intersectShape(shape: ColliderShape2D, position: Vector2, options: RayOptions = {}): Entity[] {
    if (!this.bus)
      throw new Error('Physics2D.intersectShape needs an active physics script phase.');
    return this.bus.queries2d.intersectShape(shape, position, options);
  }

  interpolatedPosition(entity: Entity): Vector2 | null {
    return this.bus?.interpolatedPosition2d(entity.id) ?? null;
  }

  resetPhysicsInterpolation(entity: Entity): void {
    if (entity.get(Body3D) ?? entity.get(CharacterBody3D)) {
      throw wrongDimensionError('Physics2D', 'resetPhysicsInterpolation', entity);
    }
    this.bus?.resetPhysicsInterpolation2d(entity.id);
  }

  applyImpulse(entity: Entity, impulse: Vector2, at?: Vector2): void {
    const numbers: [number, number] = [impulse.x, impulse.y];
    const point: [number, number] | undefined = at && [at.x, at.y];
    checkImpulse('Physics2D', entity, numbers, point);
    this.bus?.applyImpulse2d(entity.id, numbers, point);
  }
}
