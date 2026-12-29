import { Component } from 'phi-engine/scene';
import { find, moveBy, reset } from './dimension';

/** Moves the hero, which is below a parent, away from the crate that it touches. */
export class TeleportNextToCrate extends Component {
  resets = false;

  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    if (this.steps !== 3) return;
    const hero = find(this.scene, 'Hero');
    moveBy(hero, 40, 0);
    if (this.resets) reset(hero);
  }
}
