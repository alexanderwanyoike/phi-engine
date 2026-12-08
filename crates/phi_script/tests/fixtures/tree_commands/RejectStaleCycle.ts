import { Component } from 'phi-engine/scene';

export class RejectStaleCycle extends Component {
  private updates = 0;

  override onUpdate(): void {
    this.updates += 1;
    const a = this.scene.findByName('a');
    const b = this.scene.findByName('b');
    if (!a || !b) return;
    if (this.updates === 2) {
      const singular = this.scene.spawn({ transform2d: { scaleX: 0 } });
      a.setParent(singular);
      b.setParent(a, { keepWorldTransform: false });
    }
    if (this.updates === 3 && a.parent === null && b.parent === a) this.transform2d.z = 1;
  }
}
