import { Component } from 'phi-engine/scene';

export class LastPose extends Component {
  public rejectFirst = false;

  override onUpdate(): void {
    if (this.rejectFirst) {
      this.rejectFirst = false;
      throw new Error('reject first update');
    }
  }

  override onDestroy(): void {
    const reader = this.scene.findByName('reader');
    if (reader) reader.transform2d.z = this.entity.worldTransform2d.position.x;
  }
}
