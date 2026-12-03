import { Component, type Entity } from 'phi-engine/scene';

/** Keeps the entity named Plain, and destroys it in onDestroy() when `active` is true. */
export class MinionKeeper extends Component {
  active = false;

  private minion: Entity | null = null;

  override onStart(): void {
    this.minion = this.scene.findByName('Plain');
  }

  override onDestroy(): void {
    if (this.active) this.minion?.destroy();
  }
}
