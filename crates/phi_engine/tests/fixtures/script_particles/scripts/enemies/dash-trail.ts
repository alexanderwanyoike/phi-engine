import { Particles } from 'phi-engine/particles';
import { Component } from 'phi-engine/scene';

const DashInk = Particles.of('assets/effects/dash-trail.vfx');

/**
 * Moves one unit along x in each update. The dash trail emits from the second to the fourth
 * update.
 */
export class DashTrail extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    this.entity.transform3d.x += 1;
    const trail = this.get(DashInk)?.emitter('trail');
    if (!trail) return;
    if (this.updates === 2) trail.emitting = true;
    if (this.updates === 5) trail.emitting = false;
  }
}
