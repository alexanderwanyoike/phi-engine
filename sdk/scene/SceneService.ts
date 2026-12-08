import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { Entity } from './Entity';
import type { ShadowMarkerPatch } from './ShadowMarkerPatch';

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
  change(path: string): void {
    this.bus?.changeScene(path);
  }

  /** True adds a shadow marker. False removes it. Omit a marker to keep its state. */
  setShadowMarkers(entity: Entity, patch: ShadowMarkerPatch): void {
    if (!entity.isAlive) throw new Error('The entity no longer exists');
    if (!patch || typeof patch !== 'object' || Array.isArray(patch)) {
      throw new TypeError('Expected a shadow marker patch');
    }
    for (const [key, value] of Object.entries(patch)) {
      if (
        (key !== 'notShadowCaster' && key !== 'notShadowReceiver') ||
        typeof value !== 'boolean'
      ) {
        throw new TypeError(`Invalid shadow marker ${key}`);
      }
    }
    this.bus?.setShadowMarkers(entity.id, patch);
  }
}
