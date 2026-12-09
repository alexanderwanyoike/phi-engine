import { Input } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class MouseRecorder extends Component {
  public fixed = false;

  override onFixedUpdate(): void {
    if (this.fixed) this.record();
  }

  override onUpdate(): void {
    if (!this.fixed) this.record();
  }

  private record(): void {
    const delta = Input.mouseDelta();
    this.transform2d.x += delta.x;
    this.transform2d.y += delta.y;
    this.transform2d.rotation = delta.x;
    this.transform2d.z = delta.y;
  }
}

registerComponents({ MouseRecorder });
