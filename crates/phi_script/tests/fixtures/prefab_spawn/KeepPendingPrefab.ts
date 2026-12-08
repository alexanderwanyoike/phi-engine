import { Component } from 'phi-engine/scene';

export class KeepPendingPrefab extends Component {
  override onStart(): void {
    const old = this.scene.findByName('old');
    if (!old) throw new Error('missing parent');
    const root = this.scene.spawnPrefab('prefabs/room.pfb');
    root.findChild('leaf')?.setParent(old, { keepWorldTransform: false });
    throw new Error('retry the moved prefab child');
  }

  override onUpdate(): void {
    const root = this.scene.findByName('room');
    if (root?.findChild('leaf')?.parent === root) this.transform2d.z = 1;
  }
}
