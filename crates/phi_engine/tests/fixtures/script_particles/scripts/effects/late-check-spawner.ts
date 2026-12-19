import { Component } from 'phi-engine/scene';

/**
 * Spawns two hit sparks before their effect loads, one with an emitter name that the effect
 * does not have and one with a patch that the effect refuses.
 */
export class LateCheckSpawner extends Component {
  override onStart(): void {
    const effect = 'assets/effects/hit-spark.vfx';
    this.scene.spawn({
      name: 'LateName',
      transform3d: { x: 0, y: 0, z: 0 },
      particles: { effect, emitters: { sharsd: { rate: 4 } } },
    });
    this.scene.spawn({
      name: 'LateImage',
      transform3d: { x: 0, y: 0, z: 0 },
      particles: { effect, emitters: { shards: { image: 'assets/images/ink.png' } } },
    });
  }
}
