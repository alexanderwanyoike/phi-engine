import { Body3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { rigOf } from './EnemyRig';
import { hipsOf } from './hipsOf';
import { report } from './report';

/**
 * Starts the ragdoll from Chest, so Hips stays on the clip. In the next step, it stops and starts
 * again in the same phase.
 */
export class StartFrom extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    const rig = rigOf(this.entity);
    if (!rig) return;
    this.steps += 1;
    const hips = hipsOf(this.entity);
    const chest = hipsOf(this.entity)?.findChild('Spine')?.findChild('Chest');
    const kinds = () => ({
      hips: hips?.get(Body3D)?.kind ?? null,
      chest: chest?.get(Body3D)?.kind ?? null,
      arm: chest?.findChild('LeftArm')?.get(Body3D)?.kind ?? null,
    });
    if (this.steps === 1) {
      rig.startRagdoll({ from: 'Chest' });
      report(this.scene, 'from start', { ragdoll: rig.ragdoll, ...kinds() });
    } else if (this.steps === 2) {
      report(this.scene, 'from next', { ragdoll: rig.ragdoll, ...kinds() });
      rig.stopRagdoll();
      rig.startRagdoll({ from: 'Chest' });
      report(this.scene, 'from stop and start', kinds());
    } else if (this.steps === 3) {
      report(this.scene, 'from after', { ragdoll: rig.ragdoll, ...kinds() });
    }
  }
}
