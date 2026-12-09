import { Cursor, Input } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class PendingProbe extends Component {
  override onFixedUpdate(): void {
    if (Input.cursor() === Cursor.Pending) this.transform2d.x = 1;
    if (Input.cursor() === Cursor.Locked) this.transform2d.x = 2;
  }
}

registerComponents({ PendingProbe });
