import { Component } from 'phi-engine/scene';

import { RiftGate } from './rift-gate';

/** Closes the gate in its odd updates and opens it in its even updates. */
export class GateSwitch extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    this.getComponent(RiftGate)?.show(this.updates % 2 === 0);
  }
}
