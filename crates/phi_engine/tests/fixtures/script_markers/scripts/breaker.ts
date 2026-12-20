import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Destroys the body at the contact. The hit marker of the same step must not fire. */
export class Breaker extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => {
      this.entity.findChild('Body')?.destroy();
      report(this, { breaker: 'contact' });
    });
    fighter?.onMarker('hit', () => report(this, { breaker: 'hit' }));
  }
}
