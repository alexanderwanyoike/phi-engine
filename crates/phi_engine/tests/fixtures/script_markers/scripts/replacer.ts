import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Adds a contact callback in onStart and replaces it in each fixed step. */
export class Replacer extends Component {
  private steps = 0;

  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => report(this, { callback: 'first' }));
  }

  override onFixedUpdate(): void {
    this.steps += 1;
    const step = this.steps;
    fighterOf(this)?.onMarker('contact', () => report(this, { callback: 'step', step }));
  }
}
