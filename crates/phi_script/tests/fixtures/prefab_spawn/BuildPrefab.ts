import { Component } from 'phi-engine/scene';
import { Marker } from './Marker';

export class BuildPrefab extends Component {
  override onStart(): void {
    const room = this.scene.spawnPrefab('prefabs/room.pfb', {
      name: 'instance',
      tag: 'level',
      parent: this.entity,
      transform2d: { x: 9 },
      transform3d: { y: 10 },
    });
    const leaf = room.findChild('leaf');
    if (
      room.parent !== this.entity ||
      room.name !== 'instance' ||
      room.tag !== 'level' ||
      room.transform2d.y !== 2 ||
      room.transform2d.x !== 9 ||
      room.transform3d.x !== 4 ||
      room.transform3d.y !== 10 ||
      leaf?.getComponent(Marker)?.value !== 42 ||
      room.getComponent(Marker)?.value !== 8
    ) {
      throw new Error('the prefab copy is incomplete');
    }
    leaf.transform2d.x = 7;
    this.transform2d.z = 1;
  }
}
