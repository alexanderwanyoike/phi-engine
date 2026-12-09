import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { ScenePath } from './ScenePath';

export class SceneService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  /**
   * Changes to the scene at `path`, such as `'scenes/title.scn'`, at the start of the
   * next frame. Each component of the old scene gets `onDestroy()`, and all entities and
   * interface elements go. The new scene then starts as at the start of the game. The path must
   * be a relative path in the project, to a `.scn` file in the folder of the entry scene.
   * If the scripts ask for more than one scene in a frame, the last valid scene loads.
   */
  change(path: ScenePath): void {
    this.bus?.changeScene(path);
  }
}
