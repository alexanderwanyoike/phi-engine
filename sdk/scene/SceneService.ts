import type { EngineOutputBus } from '../runtime/EngineOutputBus';

export class SceneService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  /**
   * Changes to the scene at `path`, such as `'scenes/title.scene.json'`, after the update step
   * of this frame. Each component of the old scene gets `onDestroy()`, and all entities and
   * interface elements go. The new scene then starts as at the start of the game. The path must
   * be a relative path in the project. If a script asks for more than one scene in a frame,
   * the last one loads.
   */
  change(path: string): void {
    this.bus?.changeScene(path);
  }
}
