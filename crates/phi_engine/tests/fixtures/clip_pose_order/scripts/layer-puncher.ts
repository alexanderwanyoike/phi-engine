import { Component, type Entity } from 'phi-engine/scene';

import { layeredFighterOf } from './fighter';
import { report } from './report';

/** Punches on the upper layer and stops the layer at the first trigger enter. */
export class LayerPuncher extends Component {
  private steps = 0;

  override onStart(): void {
    const fighter = layeredFighterOf(this);
    fighter?.layer('upper').play('Punch');
    fighter?.onMarker('contact', () => report(this, { contact: this.steps }));
  }

  override onFixedUpdate(): void {
    this.steps += 1;
  }

  override onTriggerEnter(_other: Entity): void {
    layeredFighterOf(this)?.layer('upper').stop();
  }
}
