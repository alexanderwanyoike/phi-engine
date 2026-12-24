import { Component } from 'phi-engine/scene';
import { expectClass } from './expectClass';

export class PlacePrefabs extends Component {
  override onStart(): void {
    const placed = this.scene.spawnPrefab('prefabs/body.pfb');
    expectClass(placed, 3, 'A prefab with no transform');
    const placed2d = this.scene.spawnPrefab('prefabs/body.pfb', { transform2d: { x: 4 } });
    expectClass(placed2d, 2, 'A prefab that gets a 2D transform');
    this.transform2d.x = 1;
  }
}
