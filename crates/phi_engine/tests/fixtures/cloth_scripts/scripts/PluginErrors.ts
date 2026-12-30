import { Component } from 'phi-engine/scene';

import { HeroRig } from './HeroRig';
import { message } from './message';
import { report } from './report';

/** Reports the rig and the error of the cloth call once. The ragdoll start comes last. */
export class PluginErrors extends Component {
  private done = false;

  override onFixedUpdate(): void {
    const rig = this.entity.findChild('Body')?.get(HeroRig) ?? null;
    if (this.done) return;
    this.done = true;
    report(this.scene, 'plugins', {
      rig: rig !== null,
      cloth: message(() => rig?.cloth('tail_a' as never)),
    });
    rig?.startRagdoll();
  }
}
