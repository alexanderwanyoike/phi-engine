import { Input, Press } from 'phi-engine/input';
import { Component, Scene, type ScenePath } from 'phi-engine/scene';

/** Changes to the other gallery scene when the player presses `switch_scene`. */
export class SceneSwitch extends Component {
  public next: ScenePath = 'scenes/gallery-side.scn';

  override onUpdate(): void {
    if (Input.action('switch_scene', Press.WasPressed)) Scene.change(this.next);
  }
}
