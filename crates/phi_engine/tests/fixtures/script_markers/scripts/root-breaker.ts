import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/**
 * Moves the fighter and then destroys it at the contact. The destroy waits for the move, and the
 * body is a child of the fighter, so the hit marker of the step must not reach the watcher.
 */
export class RootBreaker extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => {
      this.entity.setParent(null);
      this.entity.destroy();
      report(this, { breaker: 'contact' });
    });
  }
}
