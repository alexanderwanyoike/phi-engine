import { Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

export class ReadWorldMove extends Component {
  private moved = false;

  override onUpdate(): void {
    const child = this.scene.findByName('child');
    if (!child) return;
    if (this.moved) {
      this.transform2d.z = child.transform2d.x;
    } else {
      child.setWorldPosition2d(new Vector2(15, 0));
      this.moved = true;
    }
  }
}
