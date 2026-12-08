import { Cursor, Input, Press } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class MouseProbe extends Component {
  override onFixedUpdate(): void {
    if (Input.action('ui_accept', Press.WasPressed)) Input.setCursor(Cursor.Locked);
    if (Input.action('ui_back', Press.WasPressed)) Input.setCursor(Cursor.Free);
    if (Input.action('ui_up', Press.WasPressed)) Input.setCursor(Cursor.Hidden);
    const movement = Input.mouseDelta();
    this.transform3d.x = movement.x;
    this.transform3d.y = movement.y;
    this.transform3d.z = [Cursor.Free, Cursor.Pending, Cursor.Locked, Cursor.Hidden].indexOf(
      Input.cursor(),
    );
  }
}

registerComponents({ MouseProbe });
