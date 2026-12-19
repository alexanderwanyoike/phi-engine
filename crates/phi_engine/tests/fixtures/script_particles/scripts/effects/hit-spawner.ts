import { Color } from 'phi-engine/math';
import { Component, type Entity } from 'phi-engine/scene';

/** Spawns a one-shot hit burst in its first update, and reports when the burst is gone. */
export class HitSpawner extends Component {
  private hit: Entity | null = null;

  private reported = false;

  override onUpdate(): void {
    if (!this.hit) {
      this.hit = this.scene.spawn({
        name: 'Hit',
        transform3d: { x: 0, y: 1, z: 0 },
        particles: {
          effect: 'assets/effects/hit-spark.vfx',
          tint: new Color(1, 0.5, 0.25, 1),
          despawnWhenDone: true,
        },
      });
    } else if (!this.hit.isAlive && !this.reported) {
      this.reported = true;
      this.scene.spawn({ name: JSON.stringify('the hit is gone') });
    }
  }
}
