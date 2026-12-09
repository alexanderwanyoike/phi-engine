import { Component } from 'phi-engine/scene';

export class ReadRetainedChild extends Component {
  private updates = 0;

  override onStart(): void {
    this.scene.spawn({ name: 'script parent', transform2d: { x: 5 } });
  }

  override onUpdate(): void {
    this.updates += 1;
    const child = this.scene.findByName('child');
    if (this.updates === 3 && child?.parent === null && !this.scene.findByName('script parent')) {
      child.transform2d.x = 19;
      this.transform2d.z = child.worldTransform2d.position.x;
    }
  }
}
