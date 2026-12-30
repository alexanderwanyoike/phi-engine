import { Body3D, Collider3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

export class PhysicsPrefab extends Component {
  override onStart(): void {
    const root = this.scene.spawnPrefab('prefabs/room.pfb');
    if (root.get(Body3D)?.kind !== 'dynamic') throw new Error('The prefab body is absent.');
    if (!root.get(Collider3D)) throw new Error('The prefab root collider is absent.');
    const child = root.findChild('collider');
    if (!child?.get(Collider3D)?.sensor) throw new Error('The prefab child collider is absent.');
    this.transform2d.x = 1;
  }
}
