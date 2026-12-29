import { Body3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { rigOf } from './EnemyRig';
import { hipsOf } from './hipsOf';
import { report } from './report';

/** Starts the ragdoll and throws in the same step. Then it reports what the scripts see. */
export class StartAndThrow extends Component {
  private thrown = false;

  override onFixedUpdate(): void {
    const rig = rigOf(this.entity);
    if (!rig) return;
    if (this.thrown) {
      const hips = hipsOf(this.entity)?.get(Body3D)?.kind ?? null;
      report(this.scene, 'after the throw', { ragdoll: rig.ragdoll, hips });
      this.thrown = false;
      return;
    }
    if (this.entity.tag === 'done') return;
    this.entity.tag = 'done';
    rig.startRagdoll();
    this.thrown = true;
    throw new Error('this step fails');
  }
}
