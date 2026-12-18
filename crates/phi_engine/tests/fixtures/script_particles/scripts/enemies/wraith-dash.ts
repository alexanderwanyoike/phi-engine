import { Component } from 'phi-engine/scene';

import { WraithInk } from './wraith-ink';

/** Compresses the plume and starts the trail in its first update, and resets the plume next. */
export class WraithDash extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const ink = this.get(WraithInk);
    if (this.updates === 1) {
      // The wraith compresses its plume, then trails ink in a dash
      ink?.emitter('plume').set({ spreadDegrees: 6, speed: [0.1, 0.2] });
      if (ink) ink.emitter('trail').emitting = true;
    } else if (this.updates === 2) {
      ink?.emitter('plume').reset();
    }
  }
}
