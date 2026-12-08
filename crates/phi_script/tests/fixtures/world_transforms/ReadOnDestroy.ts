import { Component } from 'phi-engine/scene';

export class ReadOnDestroy extends Component {
  override onDestroy(): void {
    const survivor = this.scene.findByName('survivor');
    if (survivor) survivor.transform2d.z = survivor.worldTransform2d.position.x;
  }
}
