import { Vector2 } from 'phi-engine/math';
import { Component } from 'phi-engine/scene';

export class DestroyAfterWorldMove extends Component {
  override onUpdate(): void {
    this.scene.findByName('child')?.setWorldPosition2d(new Vector2(15, 0));
    this.entity.destroy();
  }
}
