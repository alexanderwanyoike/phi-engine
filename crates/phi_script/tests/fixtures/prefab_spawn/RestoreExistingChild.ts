import { Component } from 'phi-engine/scene';

export class RestoreExistingChild extends Component {
  override onStart(): void {
    const old = this.scene.findByName('old');
    const child = this.entity.findChild('existing child');
    if (!old || !child) throw new Error('missing tree');
    const room = this.scene.spawnPrefab('prefabs/room.pfb', { parent: old });
    child.setParent(room, { keepWorldTransform: false });
    throw new Error('retry the existing child');
  }

  override onUpdate(): void {
    if (this.entity.findChild('existing child')?.parent === this.entity) this.transform2d.z = 1;
  }
}
