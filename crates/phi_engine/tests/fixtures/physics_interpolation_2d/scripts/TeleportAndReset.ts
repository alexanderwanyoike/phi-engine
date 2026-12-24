import { Time } from 'phi-engine/game';
import { Physics2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

import { find } from './find';

export class TeleportAndReset extends Component {
  override onUpdate(): void {
    if (Time.frame !== 2) return;
    this.transform2d.y = 20;
    Physics2D.resetPhysicsInterpolation(this.entity);
    const shown = Physics2D.interpolatedPosition(this.entity);
    if (shown) find(this.scene, 'Witness').transform2d.position = shown;
  }
}
