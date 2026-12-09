import { Component } from 'phi-engine/scene';

export class RetryPrefab extends Component {
  override onStart(): void {
    this.scene.spawnPrefab('prefabs/room.pfb');
    throw new Error('retry the prefab step');
  }

  override onUpdate(): void {
    if (this.scene.findByName('room')?.findChild('leaf')) this.transform2d.z = 1;
  }
}
