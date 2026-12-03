import { Input } from 'phi-engine/input';
import { Scene } from 'phi-engine/scene';
import { Layer, Text } from 'phi-engine/ui';
import { Counted } from './Counted';

/**
 * Shows a text, spawns an entity with a counted component, and changes to the scene at `next`
 * on the next action, also while the game is paused.
 */
export class SceneSwitch extends Counted {
  static runsWhenPaused = true;

  next = '';

  override onStart(): void {
    super.onStart();
    this.ui.add(new Layer({}, [new Text('First scene')]));
    this.scene.spawn({ name: 'Spawned', components: [{ type: Counted }] });
  }

  override onUpdate(_dt: number): void {
    if (Input.actionJustPressed('next')) Scene.change(this.next);
  }
}
