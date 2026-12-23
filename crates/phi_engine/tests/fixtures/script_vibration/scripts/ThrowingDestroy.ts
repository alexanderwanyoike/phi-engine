import { Input } from 'phi-engine/input';
import { Component, Scene } from 'phi-engine/scene';

/** Plays a long pulse, changes to the scene at `next`, and throws in `onDestroy`. */
export class ThrowingDestroy extends Component {
  next = '';

  private frames = 0;

  override onUpdate(): void {
    this.frames += 1;
    if (this.frames === 1) Input.vibrate({ strength: 0.5, seconds: 3 });
    if (this.frames === 3) Scene.change(this.next);
  }

  override onDestroy(): void {
    throw new Error('This onDestroy fails.');
  }
}
