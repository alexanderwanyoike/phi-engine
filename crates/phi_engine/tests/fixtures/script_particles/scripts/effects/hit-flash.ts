import { Color } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

import { HitBurst } from './hit-burst';

/** Bursts and tints the shards in its first update, and clears them in its second. */
export class HitFlash extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const hit = this.get(HitBurst);
    if (!hit) return;
    if (this.updates === 1) {
      hit.emitter('shards').burst(5);
      hit.tint = new Color(1, 0.5, 0.25, 1);
    } else if (this.updates === 2) {
      hit.clear();
    }
  }
}
