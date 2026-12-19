import { Color } from 'phi-engine/math';
import { Component, type Entity } from 'phi-engine/scene';

import { RiftSparks } from './rift-sparks';

/** Spawns rift sparks in its first update, and reports their particles in each update. */
export class SparkSpawner extends Component {
  private sparks: Entity | null = null;

  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    this.sparks ??= this.scene.spawn({
      name: 'Sparks',
      transform3d: { x: 0, y: 0, z: 0 },
      particles: { effect: 'assets/effects/rift-sparks.vfx', tint: new Color(0.5, 0.5, 1, 1) },
    });
    const particles = this.sparks.get(RiftSparks);
    if (!particles) throw new Error('The spawned sparks have no particles.');
    const report = {
      update: this.updates,
      effect: particles.effect,
      playing: particles.playing,
      tint: particles.tint.toArray(),
      count: particles.emitter('sparks').count,
    };
    this.scene.spawn({ name: JSON.stringify(report) });
  }
}
