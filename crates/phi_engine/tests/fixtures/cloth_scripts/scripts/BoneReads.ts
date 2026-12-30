import { Component, type Transform3D } from 'phi-engine/scene';

import { report } from './report';

/** Free bones of both tails: below the pins, in the middle and at the tips. */
const BONES = ['TailA_3_0', 'TailA_15_1', 'TailA_30_2', 'TailB_30_0'];

function values(t: Transform3D): number[] {
  const { rotation } = t;
  return [t.x, t.y, t.z, rotation.x, rotation.y, rotation.z, rotation.w];
}

/**
 * Reports in each fixed step the poses that the scripts read of some free bones: the transform and
 * a transform that it kept from its start.
 */
export class BoneReads extends Component {
  private readonly kept = new Map<string, Transform3D>();

  private steps = 0;

  override onStart(): void {
    for (const name of BONES) {
      const bone = this.scene.findByName(name);
      if (bone) this.kept.set(name, bone.transform3d);
    }
  }

  override onFixedUpdate(): void {
    this.steps += 1;
    const bones = BONES.map((name) => {
      const bone = this.scene.findByName(name);
      const kept = this.kept.get(name);
      return {
        name,
        local: bone ? values(bone.transform3d) : null,
        kept: kept ? values(kept) : null,
      };
    });
    report(this.scene, 'bones', { step: this.steps, bones });
  }
}
