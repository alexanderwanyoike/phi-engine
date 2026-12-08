import { Component } from 'phi-engine/scene';

export class CancelPendingPrefab extends Component {
  override onStart(): void {
    const parent = this.scene.findByName('old');
    if (!parent) throw new Error('missing parent');
    const root = this.scene.spawnPrefab('prefabs/room.pfb', { parent });
    root.findChild('leaf')?.setParent(this.entity, { keepWorldTransform: false });
    throw new Error('retry after making a prefab');
  }

  override onUpdate(): void {
    if (!this.scene.findByName('room') && !this.scene.findByName('leaf'))
      this.transform2d.z = 1;
  }
}
