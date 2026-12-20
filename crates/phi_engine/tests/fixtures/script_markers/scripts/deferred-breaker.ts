import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Moves the body and then destroys it at the contact. The hit marker of the step must not fire. */
export class DeferredBreaker extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => {
      const body = this.entity.findChild('Body');
      body?.setParent(null);
      body?.destroy();
      report(this, { breaker: 'contact' });
    });
    fighter?.onMarker('hit', () => report(this, { breaker: 'hit' }));
  }
}
