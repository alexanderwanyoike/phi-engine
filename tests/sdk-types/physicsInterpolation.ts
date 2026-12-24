import { Time } from 'phi-engine/game';
import { Vector2, Vector3 } from 'phi-engine/math';
import { Physics, Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class InterpolationProbe extends Component {
  override onUpdate(): void {
    const fraction: number = Time.fixedFraction;
    const position: Vector3 | null = Physics.interpolatedPosition(this.entity);
    if (position) this.transform3d.position = position.scale(fraction);
    const flat: Vector2 | null = Physics2D.interpolatedPosition(this.entity);
    if (flat) this.transform2d.position = flat.scale(fraction);
    // @ts-expect-error A 2D body has a Vector2.
    const wrong: Vector3 | null = Physics2D.interpolatedPosition(this.entity);
    if (wrong) Physics2D.resetPhysicsInterpolation(this.entity);
    // @ts-expect-error The read-only fraction comes from the engine.
    Time.fixedFraction = 1;
    // @ts-expect-error The engine owns elapsed time.
    Time.elapsed = 0;
    // @ts-expect-error The engine owns frame time.
    Time.delta = 0;
    // @ts-expect-error The engine owns fixed step time.
    Time.fixedDelta = 0;
    // @ts-expect-error The engine owns the frame number.
    Time.frame = 0;
    // @ts-expect-error Game code cannot synchronize the engine clock.
    Time.sync = () => undefined;
  }
}
