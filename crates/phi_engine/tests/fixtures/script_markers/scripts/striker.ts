import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Punches and reports each contact with the number of its fixed step. */
export class Striker extends Component {
  private steps = 0;

  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', (marker) => {
      report(this, { ...marker, step: this.steps });
    });
  }

  override onFixedUpdate(): void {
    this.steps += 1;
  }
}
