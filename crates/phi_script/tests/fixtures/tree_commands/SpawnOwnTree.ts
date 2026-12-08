import { Component } from 'phi-engine/scene';

export class SpawnOwnTree extends Component {
  override onStart(): void {
    this.scene.spawn({
      name: 'script root',
      children: [{ name: 'script child', transform2d: {} }],
    });
  }
}
