import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';

const OFF = 20;
const TUNE_AND_ON = 40;
const RESET = 60;

/** Turns tail_a off, tunes it and turns it on, and resets it, at the steps of the agent test. */
export class ClothSteps extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
    const tail = this.entity.findChild('Body')?.get(HeroRig)?.cloth('tail_a');
    if (!tail) return;
    if (this.steps === OFF) tail.enabled = false;
    if (this.steps === TUNE_AND_ON) {
      tail.set({ damping: 8 });
      tail.enabled = true;
    }
    if (this.steps === RESET) tail.reset();
  }
}
