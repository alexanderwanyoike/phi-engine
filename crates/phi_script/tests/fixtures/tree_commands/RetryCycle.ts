import { Component } from 'phi-engine/scene';

export class RetryCycle extends Component {
  override onStart(): void {
    const a = this.scene.findByName('a');
    const b = this.scene.findByName('b');
    if (a && b) a.setParent(b);
    throw new Error('retry');
  }

  override onUpdate(): void {
    const a = this.scene.findByName('a');
    const b = this.scene.findByName('b');
    if (a?.parent === b && b?.parent === a) throw new Error('the copied tree became cyclic');
    if (a?.parent === null && b?.parent === a) this.transform2d.z = 1;
  }
}
