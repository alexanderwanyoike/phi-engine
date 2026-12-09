import { Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

export class RetryLocal extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const child = this.scene.findByName('child');
    if (this.updates === 1) child?.setWorldPosition2d(new Vector2(15, 0));
    if (this.updates === 2 && child?.transform2d?.x === 10) {
      child.transform2d.x = 19;
      throw new Error('retry local acknowledgment');
    }
  }
}
