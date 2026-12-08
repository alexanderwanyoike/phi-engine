import type { Vector3 } from '../math/Vector3';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from '../scene/Entity';
import { Body } from './Body';
import { Collider2D } from './Collider2D';
import type { PhysicsService } from './PhysicsService';

export class RuntimePhysics implements PhysicsService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  interpolatedPosition(entity: Entity): Vector3 | null {
    return this.bus?.interpolatedPosition(entity.id) ?? null;
  }

  resetPhysicsInterpolation(entity: Entity): void {
    this.bus?.resetPhysicsInterpolation(entity.id);
  }

  /** Applies an impulse to a dynamic 3D body on the next fixed step. */
  applyImpulse(entity: Entity, impulse: Vector3): void {
    const body = entity.get(Body);
    const collider2d = entity.get(Collider2D) !== null;
    if (!entity.isAlive || body?.kind !== 'dynamic' || collider2d) {
      throw new RangeError(
        "Physics.applyImpulse needs a live 3D entity, such as a crate with Body.kind = 'dynamic'. " +
          `It got entity ${entity.id} (body ${body?.kind ?? 'none'}, live ${entity.isAlive}, collider2d ${collider2d}).`,
      );
    }
    const numbers = impulse.toArray();
    if (!numbers.every((number) => Number.isFinite(Math.fround(number)))) {
      throw new RangeError(
        'Physics.applyImpulse needs a finite Vector3, such as new Vector3(0, 1, 0). ' +
          `It got (${numbers.join(', ')}).`,
      );
    }
    this.bus?.applyImpulse(entity.id, numbers);
  }
}
