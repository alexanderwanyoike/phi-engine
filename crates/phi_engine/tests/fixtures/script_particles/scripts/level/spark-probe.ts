import type { ParticleEmitter, Particles } from 'phi-engine/particles';
import { Component } from 'phi-engine/scene';

import { RiftSparks } from './rift-sparks';

function describe(sparks: Particles, emitter: ParticleEmitter): object {
  return {
    effect: sparks.effect,
    playing: sparks.playing,
    finished: sparks.finished,
    tint: sparks.tint.toArray(),
    name: emitter.name,
    emitting: emitter.emitting,
    count: emitter.count,
  };
}

/** Reports the getters before and after its call in each update, and stops in the second. */
export class SparkProbe extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const sparks = this.get(RiftSparks);
    if (!sparks) throw new Error('The gate has no sparks.');
    const emitter = sparks.emitter('sparks');
    const before = describe(sparks, emitter);
    if (this.updates === 2) sparks.stop();
    const after = describe(sparks, emitter);
    this.scene.spawn({ name: JSON.stringify({ update: this.updates, before, after }) });
  }
}
