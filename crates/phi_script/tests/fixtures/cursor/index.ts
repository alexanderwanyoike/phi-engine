import { Cursor, Input } from 'phi-engine/input';
import { Component, registerComponents } from 'phi-engine/scene';

class CursorProbe extends Component {
  private step = 0;

  override onFixedUpdate(): void {
    const expected = [Cursor.Free, Cursor.Free, Cursor.Locked, Cursor.Hidden, Cursor.Free];
    if (Input.cursor() !== expected[this.step]) throw new Error(`Wrong cursor state at ${this.step}`);
    if (this.step === 0) {
      if (!Object.isFrozen(Cursor) || Object.values(Cursor).join(',') !== 'free,hidden,locked,pending') {
        throw new Error('Wrong cursor values');
      }
      Input.setCursor(Cursor.Locked);
    } else if (this.step === 1) {
      Input.setCursor(Cursor.Locked, { freeInMenus: false });
    } else if (this.step === 2) {
      Input.setCursor(Cursor.Hidden);
    } else if (this.step === 3) {
      Input.setCursor(Cursor.Free);
    }
    if (Input.cursor() !== expected[this.step]) throw new Error('Cursor changed in the same step');
    this.step += 1;
    this.transform2d.x = this.step;
  }
}

registerComponents({ CursorProbe });
