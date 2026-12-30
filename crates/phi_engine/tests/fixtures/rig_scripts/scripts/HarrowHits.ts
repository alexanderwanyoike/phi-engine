import { Vector3 } from 'phi-engine/math';
import { Physics } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { rigOf } from './EnemyRig';
import { hipsOf } from './hipsOf';
import { report } from './report';

/**
 * The Harrow example of the ragdoll guide: a hit makes the enemy powered for a short time, and a
 * lethal hit makes it limp. The test calls `hit()` in steps 2 and 4, and stops the ragdoll after
 * it settled.
 */
export class HarrowHits extends Component {
  private recover = 0;

  private steps = 0;

  hit(push: Vector3, lethal: boolean): void {
    const rig = rigOf(this.entity);
    const chest = hipsOf(this.entity)?.findChild('Spine')?.findChild('Chest');
    if (!rig || !chest) return;
    if (lethal) {
      rig.startRagdoll();
      this.recover = 0;
    } else {
      rig.startRagdoll({ strength: 0.5 });
      this.recover = 0.4;
    }
    Physics.applyImpulse(chest, push, chest.worldTransform3d.position);
  }

  override onFixedUpdate(dt: number): void {
    this.steps += 1;
    const rig = rigOf(this.entity);
    if (!rig) return;
    if (this.steps === 2) this.hit(new Vector3(0, 0, 2), false);
    if (this.steps === 4) {
      report(this.scene, 'harrow hit', { ragdoll: rig.ragdoll });
      this.hit(new Vector3(0, 0, 6), true);
    }
    if (this.recover > 0) {
      this.recover -= dt;
      if (this.recover <= 0) rig.stopRagdoll({ blend: 0.3 });
    }
    if (this.entity.tag === '' && rig.settled) {
      this.entity.tag = 'settled';
      report(this.scene, 'harrow settled', { ragdoll: rig.ragdoll, step: this.steps });
      rig.stopRagdoll({ blend: 0.3 });
    } else if (this.entity.tag === 'settled') {
      this.entity.tag = 'stopped';
      report(this.scene, 'harrow stopped', { ragdoll: rig.ragdoll });
    }
  }
}
