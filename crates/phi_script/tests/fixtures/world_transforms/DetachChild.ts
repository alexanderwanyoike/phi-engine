import { Component, Scene } from 'phi-engine/scene';

export class DetachChild extends Component {
  public changeScene = false;
  public rejectEnd = false;

  override onUpdate(): void {
    this.entity.setParent(null, { keepWorldTransform: false });
    if (this.rejectEnd) (globalThis as typeof globalThis & { rejectEnd?: boolean }).rejectEnd = true;
    if (this.changeScene) Scene.change('scenes/next.scn');
    else this.entity.destroy();
  }

  override onDestroy(): void {
    const x = this.entity.worldTransform2d.position.x;
    if (x !== 7) throw new Error(`Expected the last child pose at 7, got ${x}.`);
    const reader = this.scene.findByName(this.rejectEnd ? 'next' : 'reader');
    if (reader) reader.transform2d.z = x;
  }
}
