import { PhysicsRig } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';
import { EnemyRig, rigOf } from './EnemyRig';
import { report } from './report';

function message(call: () => unknown): string {
  try {
    call();
    return 'no error';
  } catch (error) {
    return `${(error as Error).name}: ${(error as Error).message}`;
  }
}

/** Reports the errors of the calls of a rig once. The `Stiff` entity has no joint on Chest. */
export class RigErrors extends Component {
  override onFixedUpdate(): void {
    const rig = rigOf(this.entity);
    const stiff = rigOf(this.scene.findByName('Stiff'));
    if (!rig || !stiff || this.entity.tag === 'done') return;
    this.entity.tag = 'done';
    const body = this.entity.findChild('Body');
    report(this.scene, 'errors', {
      strength: message(() => rig.startRagdoll({ strength: 2 })),
      strengthNull: message(() => rig.startRagdoll({ strength: null as never })),
      strengthNaN: message(() => rig.startRagdoll({ strength: NaN })),
      fromNull: message(() => rig.startRagdoll({ from: null as never })),
      blendNull: message(() => rig.stopRagdoll({ blend: null as never })),
      blendInfinity: message(() => rig.stopRagdoll({ blend: Infinity })),
      from: message(() => rig.startRagdoll({ from: 'Spine' as never })),
      joint: message(() => stiff.startRagdoll()),
      blend: message(() => rig.stopRagdoll({ blend: -1 })),
      option: message(() => rig.stopRagdoll({ time: 1 } as never)),
      other: message(() => body?.get(PhysicsRig.of('assets/models/other.glb' as never))),
      none: this.entity.get(EnemyRig),
      ragdoll: rig.ragdoll,
    });
  }
}
