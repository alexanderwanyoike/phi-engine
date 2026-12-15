import { Component } from 'phi-engine/scene';

export class LastPose extends Component {
  override onDestroy(): void {
    const reader = this.scene.findByName('reader');
    if (reader) reader.transform2d.z = this.entity.worldTransform2d.position.x;
  }
}
