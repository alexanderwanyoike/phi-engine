import { Time } from 'phi-engine/game';
import { Vector2 } from 'phi-engine/math';
import { Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

import { find } from './find';

/** Writes the place that the player sees, and the fraction of the fixed step. */
export class ShownPlace extends Component {
  override onUpdate(): void {
    const shown = Physics2D.interpolatedPosition(this.entity);
    if (!(shown instanceof Vector2)) throw new Error(`It gave ${String(shown)}.`);
    const { transform2d } = find(this.scene, 'Witness');
    transform2d.position = shown;
    transform2d.z = Time.fixedFraction;
  }
}
