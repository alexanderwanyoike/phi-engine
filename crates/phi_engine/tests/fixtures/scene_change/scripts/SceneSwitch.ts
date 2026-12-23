import { Input, Press } from 'phi-engine/input';
import { Scene } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { Layer, Text } from 'phi-engine/ui';
import { Counted } from './Counted';

/**
 * Shows a text, spawns an entity with a counted component, and changes to the scene at `next`
 * on the next action, also while the game is paused. Sets `textScale` as the text scale before
 * the change when it is not 0.
 */
export class SceneSwitch extends Counted {
  static runsWhenPaused = true;

  next = '';

  textScale = 0;

  override onStart(): void {
    super.onStart();
    this.ui.add(new Layer({}, [new Text('First scene')]));
    this.scene.spawn({ name: 'Spawned', components: [{ type: Counted }] });
  }

  override onUpdate(_dt: number): void {
    if (!Input.action('next', Press.WasPressed)) return;
    if (this.textScale !== 0) Settings.textScale = this.textScale;
    Scene.change(this.next);
  }
}
