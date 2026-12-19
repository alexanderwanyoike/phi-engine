import { Component, type Entity } from 'phi-engine/scene';

/** Spawns ink with an emitter name that the effect does not have, then reports the entity. */
export class BadEmitterSpawner extends Component {
  private ink: Entity | null = null;

  override onUpdate(): void {
    if (this.ink) {
      this.scene.spawn({ name: JSON.stringify({ alive: this.ink.isAlive }) });
      return;
    }
    this.ink = this.scene.spawn({
      name: 'BadInk',
      transform3d: { x: 0, y: 0, z: 0 },
      particles: { effect: 'assets/effects/wraith-ink.vfx', emitters: { trial: { rate: 4 } } },
    });
  }
}
