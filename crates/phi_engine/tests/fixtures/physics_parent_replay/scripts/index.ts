import { Quaternion } from 'phi-engine/math';
import { Component, registerComponents } from 'phi-engine/scene';

class RotatePlatform extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    this.step += 1;
    this.transform3d.rotation = new Quaternion(0, this.step / 256, 0, 1);
  }
}

registerComponents({ RotatePlatform });
