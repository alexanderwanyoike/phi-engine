import { Input } from 'phi-engine/input';
import { Component, Scene } from 'phi-engine/scene';

/** Plays a long pulse, and then changes to the scene at `next`. Its `onDestroy` plays a pulse too. */
export class SceneChange extends Component {
  next = '';

  private frames = 0;

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 1) Input.vibrate({ strength: 0.5, seconds: 3 });
    if (this.frames === 3 && this.next) Scene.change(this.next);
  }

  override onDestroy(): void {
    Input.vibrate({ strength: 0.3, seconds: 3 });
  }
}
