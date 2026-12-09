import { Component } from 'phi-engine/scene';

export class RejectAndDestroy extends Component {
  private updates = 0;

  override onStart(): void {
    const singular = this.scene.spawn({ name: 'singular', transform2d: { scaleX: 0 } });
    const survivor = this.scene.spawn({ name: 'survivor', transform2d: { x: 3 } });
    survivor.setParent(singular);
    singular.destroy();
    const doomed = this.scene.spawn({
      name: 'doomed',
      children: [{ name: 'doomed child', transform2d: { x: 4 } }],
    });
    const target = this.scene.spawn({ name: 'target', transform2d: { scaleX: 0 } });
    doomed.findChild('doomed child')?.setParent(target);
    doomed.destroy();
  }

  override onUpdate(): void {
    this.updates += 1;
    if (this.updates !== 2) return;
    const survivor = this.scene.findByName('survivor');
    if (
      survivor?.parent === null &&
      survivor.transform2d.x === 3 &&
      !this.scene.findByName('doomed child')
    )
      this.transform2d.z = 1;
  }
}
