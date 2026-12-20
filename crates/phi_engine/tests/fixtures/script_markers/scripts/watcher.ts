import { Component } from 'phi-engine/scene';

import { Fighter } from './fighter';
import { report } from './report';

/** Watches the contacts of the fighter from another entity. */
export class Watcher extends Component {
  override onStart(): void {
    const fighter = this.scene.findByName('Fighter')?.findChild('Body')?.get(Fighter);
    fighter?.onMarker('contact', () => report(this, { watcher: 'contact' }));
  }
}
