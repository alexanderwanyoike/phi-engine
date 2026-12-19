import { Component } from 'phi-engine/scene';

import { RiftSparks } from './rift-sparks';

export class RiftGate extends Component {
  show(open: boolean): void {
    const sparks = this.get(RiftSparks);
    if (!sparks) return;
    if (open) sparks.play();
    else sparks.stop();
  }
}
