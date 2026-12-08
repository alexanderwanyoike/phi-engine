import { Component } from 'phi-engine/scene';
import { Marker } from './Marker';

export class SeparateProps extends Component {
  override onStart(): void {
    const first = this.scene.spawnPrefab('prefabs/room.pfb').getComponent(Marker);
    first?.settings.values.push(99);
    const second = this.scene.spawnPrefab('prefabs/room.pfb').getComponent(Marker);
    if (second?.settings.values.join(',') === '8') this.transform2d.z = 1;
  }
}
