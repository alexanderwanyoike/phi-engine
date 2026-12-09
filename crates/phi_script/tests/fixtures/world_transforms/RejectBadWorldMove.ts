import { Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

export class RejectBadWorldMove extends Component {
  override onUpdate(): void {
    const malformed = Object.assign(new Vector2(1, 2), { x: '12', y: null });
    try {
      this.entity.setWorldPosition2d(malformed);
    } catch (error) {
      if (!(error instanceof RangeError)) throw error;
      this.transform2d.z = 1;
    }
  }
}
