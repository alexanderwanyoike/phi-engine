import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Punches from the start and reports the contact marker with the number of its fixed step. */
export class Puncher extends Component {
  private steps = 0;

  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => report(this, { contact: this.steps }));
  }

  override onFixedUpdate(): void {
    this.steps += 1;
  }
}
