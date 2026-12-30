import { Component, type Entity } from 'phi-engine/scene';
import { find, reset } from './dimension';

function resultOf(child: Entity): string {
  try {
    reset(child);
    return 'reset';
  } catch (error) {
    return String(error);
  }
}

/** Resets each child of the parent, and spawns an entity with the result as its tag. */
export class TeleportCheck extends Component {
  override onStart(): void {
    for (const child of find(this.scene, 'Parent').children) {
      this.scene.spawn({ name: `Result of ${child.name}`, tag: resultOf(child) });
    }
  }
}
