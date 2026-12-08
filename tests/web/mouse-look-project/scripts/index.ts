import { Input } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class MouseProbe extends Component {
  override onFixedUpdate(): void {
    const movement = Input.mouseDelta();
    this.transform3d.x = movement.x;
    this.transform3d.y = movement.y;
  }
}

registerComponents({ MouseProbe });
