import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { ScenePath } from './ScenePath';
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
  change(path: ScenePath): void {
    this.bus?.changeScene(path);
  }

  /** True adds a shadow marker. False removes it. Omit a marker to keep its state. */
  setShadowMarkers(entity: Entity, patch: ShadowMarkerPatch): void {
    if (!entity?.isAlive) {
      const value = entity?.id ?? 'no entity ID';
      throw new Error(
        `Scene.setShadowMarkers needs a live entity, such as this.entity. It got ${value}.`,
      );
    }
    if (!patch || typeof patch !== 'object' || Array.isArray(patch)) {
      throw new TypeError(
        `Scene.setShadowMarkers needs an object such as { notShadowCaster: true }. It got ${String(patch)}.`,
      );
    }
    const markers = { ...patch };
    for (const [key, value] of Object.entries(markers)) {
      if (
        (key !== 'notShadowCaster' && key !== 'notShadowReceiver') ||
        (value !== undefined && typeof value !== 'boolean')
      ) {
        throw new TypeError(
          `Scene.setShadowMarkers needs a boolean field such as { notShadowCaster: true }. It got ${key}: ${String(value)}.`,
        );
      }
    }
    this.bus?.setShadowMarkers(entity.id, markers);
  }
}
