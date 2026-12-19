import { Particles } from 'phi-engine/particles';
import { Component, type Entity } from 'phi-engine/scene';

const HitSpark = Particles.of('assets/effects/hit-spark.vfx');

/**
 * Spawns two hit sparks before their effect loads, one with an emitter name that the effect
 * does not have and one with a patch that the effect refuses. Reports each change of their
 * errors. When an error comes, it resets the particles of the first and the refused emitter of
 * the second.
 */
export class ErrorProbe extends Component {
  private readonly sparks: Entity[] = [];

  private readonly last = new Map<string, unknown>();

  override onStart(): void {
    const effect = 'assets/effects/hit-spark.vfx';
    this.sparks.push(
      this.scene.spawn({
        name: 'LateName',
        transform3d: { x: 0, y: 0, z: 0 },
        particles: { effect, emitters: { sharsd: { rate: 4 } } },
      }),
      this.scene.spawn({
        name: 'LateImage',
        transform3d: { x: 0, y: 0, z: 0 },
        particles: { effect, emitters: { shards: { image: 'assets/images/ink.png' } } },
      }),
    );
  }

  override onUpdate(): void {
    for (const spark of this.sparks) {
      const particles = spark.get(HitSpark);
      if (!particles) throw new Error(`${spark.name} has no particles.`);
      const { error } = particles;
      if (this.last.has(spark.name) && this.last.get(spark.name) === error) continue;
      this.last.set(spark.name, error);
      this.scene.spawn({ name: JSON.stringify({ entity: spark.name, error }) });
      if (spark.name === 'LateImage' && error) particles.emitter('shards').reset();
      if (spark.name === 'LateName' && error) particles.reset();
    }
  }
}
