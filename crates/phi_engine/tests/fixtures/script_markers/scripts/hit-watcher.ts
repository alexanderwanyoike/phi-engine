import { Component } from 'phi-engine/scene';

import { Fighter } from './fighter';
import { report } from './report';

/** Watches the hits of the fighter from another entity. */
export class HitWatcher extends Component {
  override onStart(): void {
    const fighter = this.scene.findByName('Fighter')?.findChild('Body')?.get(Fighter);
    fighter?.onMarker('hit', () => report(this, { watcher: 'hit' }));
  }
}
