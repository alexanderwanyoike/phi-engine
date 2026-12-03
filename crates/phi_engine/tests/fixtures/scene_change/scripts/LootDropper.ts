import { Component } from 'phi-engine/scene';
import { Counted } from './Counted';

/** Spawns a counted entity in onDestroy() when `active` is true, as loot that drops. */
export class LootDropper extends Component {
  active = false;

  override onDestroy(): void {
    if (this.active) this.scene.spawn({ name: 'Loot', components: [{ type: Counted }] });
  }
}
