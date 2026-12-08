import { Component } from 'phi-engine/scene';

export class ReparentAndRetry extends Component {
  override onStart(): void {
    const other = this.scene.findByName('other');
    if (!other) throw new Error('missing parent');
    this.entity.setParent(other, { keepWorldTransform: false });
    throw new Error('retry the parent command');
  }

  override onUpdate(): void {
    if (this.entity.parent?.name === 'other') this.transform2d.z = 1;
  }
}
