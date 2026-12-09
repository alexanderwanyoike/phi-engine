import { Time } from 'phi-engine/game';
import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class InterpolationProbe extends Component {
  override onUpdate(): void {
    const fraction: number = Time.fixedFraction;
    const position: Vector3 | null = Physics.interpolatedPosition(this.entity);
    if (position) this.transform3d.position = position.scale(fraction);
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
