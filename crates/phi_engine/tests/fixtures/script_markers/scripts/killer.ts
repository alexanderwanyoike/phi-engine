import { Component } from 'phi-engine/scene';

import { fighterOf } from './fighter';
import { report } from './report';

/** Destroys the watcher at the contact, before the callback of the watcher. */
export class Killer extends Component {
  override onStart(): void {
    const fighter = fighterOf(this);
    fighter?.play('Punch');
    fighter?.onMarker('contact', () => {
      this.scene.findByName('Watcher')?.destroy();
      report(this, { killer: 'contact' });
    });
  }
}
