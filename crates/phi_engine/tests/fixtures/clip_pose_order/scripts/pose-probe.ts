import { Component, type Entity } from 'phi-engine/scene';

import { fighterOf, tipOf } from './fighter';
import { report } from './report';

/** Reports the fixed step, the tip bone and the clip time at each trigger enter. */
export class PoseProbe extends Component {
  private steps = 0;

  override onFixedUpdate(): void {
    this.steps += 1;
  }

  override onTriggerEnter(_other: Entity): void {
    report(this, {
      step: this.steps,
      tip: tipOf(this)?.transform3d.x ?? null,
      time: fighterOf(this)?.time ?? null,
    });
  }
}
