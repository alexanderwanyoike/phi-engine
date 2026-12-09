import { Component } from 'phi-engine/scene';

export class SpawnUnderOwner extends Component {
  override onStart(): void {
    this.scene.spawn({ name: 'script child', parent: this.entity, transform2d: {} });
  }
}
