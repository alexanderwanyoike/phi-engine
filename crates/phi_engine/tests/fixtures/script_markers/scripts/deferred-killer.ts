import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/**
 * Moves the watcher and then destroys it at the contact. The move waits for the engine, so the
 * destroy waits too, and the watcher stays alive in the script world until the step ends.
 */
export class DeferredKiller extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => {
      const watcher = this.scene.findByName('Watcher');
      watcher?.setParent(this.entity);
      watcher?.destroy();
      report(this, { killer: 'contact' });
    });
  }
}
