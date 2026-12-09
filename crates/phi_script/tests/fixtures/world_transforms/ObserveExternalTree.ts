import { Component } from 'phi-engine/scene';

export class ObserveExternalTree extends Component {
  override onUpdate(): void {
    const child = this.scene.findByName('child');
    if (child) this.transform2d.z = child.worldTransform2d.position.x;
  }
}
