import type { Vector3 } from '../math/Vector3';
import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from '../scene/Entity';
import { Body } from './Body';

export class PhysicsService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  /** Applies an impulse to a dynamic 3D body on the next fixed step. */
  applyImpulse(entity: Entity, impulse: Vector3): void {
    if (!entity.isAlive || entity.get(Body)?.kind !== 'dynamic') {
      throw new RangeError('Physics.applyImpulse needs a live entity with a dynamic Body.');
    }
    const numbers = impulse.toArray();
    if (!numbers.every((number) => Number.isFinite(Math.fround(number)))) {
      throw new RangeError(
        `Physics.applyImpulse needs a finite Vector3. It got (${numbers.join(', ')}).`,
      );
    }
    this.bus?.applyImpulse(entity.id, numbers);
  }
}
