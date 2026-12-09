import { Component } from 'phi-engine/scene';

export class ObserveMissing extends Component {
  private seen = false;

  override onUpdate(): void {
    if (this.scene.findByName('script child')) this.seen = true;
    else if (this.seen) this.transform2d.z = 1;
  }
}
