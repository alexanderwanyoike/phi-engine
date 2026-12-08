import { Component } from 'phi-engine/scene';

export class ReadDetachedRoot extends Component {
  override onUpdate(): void {
    const child = this.scene.findByName('child');
    if (child?.parent === null) {
      child.transform2d.x = 19;
      this.transform2d.z = child.worldTransform2d.position.x;
    }
  }
}
