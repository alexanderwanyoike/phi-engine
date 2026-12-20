import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Listens for a block marker in the second fixed step, after an agent added it. */
export class LateListener extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    if (this.steps !== 2) return;
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('block', (marker) => report(this, { block: marker.time }));
  }
}
