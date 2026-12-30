import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';

const STEP = 30;

/** Turns tail_a off and on in one phase. The second write has the value that the getter gives. */
export class OffAndOn extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    if (this.steps !== STEP) return;
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (!tail) return;
    tail.enabled = false;
    tail.enabled = true;
  }
}
