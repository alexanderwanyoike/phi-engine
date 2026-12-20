import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Adds a hit callback in the contact callback. The hit marker is in the same step. */
export class Chainer extends Component {
  private steps = 0;

  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch', { loop: true });
    fighter?.onMarker('contact', () => {
      report(this, { contact: this.steps });
      fighter.onMarker('hit', () => report(this, { hit: this.steps }));
    });
  }

  override onFixedUpdate(): void {
    this.steps += 1;
  }
}
