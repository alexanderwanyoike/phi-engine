import type { Vector2 } from '../math/Vector2';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from '../scene/Entity';
import { checkImpulse } from './checkImpulse';
import type { Physics2DService } from './Physics2DService';

export class RuntimePhysics2D implements Physics2DService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  interpolatedPosition(entity: Entity): Vector2 | null {
    return this.bus?.interpolatedPosition2d(entity.id) ?? null;
  }

  resetPhysicsInterpolation(entity: Entity): void {
    this.bus?.resetPhysicsInterpolation2d(entity.id);
  }

  applyImpulse(entity: Entity, impulse: Vector2): void {
    const numbers: [number, number] = [impulse.x, impulse.y];
    checkImpulse('Physics2D', entity, numbers);
    this.bus?.applyImpulse2d(entity.id, numbers);
  }
}
