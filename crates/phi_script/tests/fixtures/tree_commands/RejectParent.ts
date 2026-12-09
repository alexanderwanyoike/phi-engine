import { Component } from 'phi-engine/scene';

export class RejectParent extends Component {
  private tried = false;

  override onStart(): void {
    this.scene.spawn({ name: 'singular', transform2d: { scaleX: 0 } });
    this.scene.spawn({ name: 'child', transform2d: { x: 3 } });
  }

  override onUpdate(): void {
    const child = this.scene.findByName('child');
    const parent = this.scene.findByName('singular');
    if (!child || !parent) throw new Error('missing test entities');
    if (!this.tried) {
      this.tried = true;
      child.setParent(parent);
    } else if (child.parent === null && child.transform2d.x === 3 && !parent.children.length) {
      this.transform2d.z = 1;
    }
  }
}
