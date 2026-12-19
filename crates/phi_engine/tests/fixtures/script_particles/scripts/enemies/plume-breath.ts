import { Component } from 'phi-engine/scene';

import { WraithInk } from './wraith-ink';

/** Compresses the plume in its first update, and gives the plume its file values in its third. */
export class PlumeBreath extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const ink = this.get(WraithInk);
    if (!ink) return;
    if (this.updates === 1) {
      ink.clear();
      ink.emitter('plume').set({ spreadDegrees: 6, speed: [0.1, 0.2] });
    } else if (this.updates === 3) {
      ink.clear();
      ink.emitter('plume').reset();
    }
  }
}
