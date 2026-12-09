import type { ScenePath } from './ScenePath';
import type { Entity } from './Entity';
import type { ShadowMarkerPatch } from './ShadowMarkerPatch';

export interface SceneService {
  /**
   * Changes to the scene at `path`, such as `'scenes/title.scn'`, at the start of the
   * next frame. Each component of the old scene gets `onDestroy()`, and all entities and
   * interface elements go. The new scene then starts as at the start of the game. The path must
   * be a relative path in the project, to a `.scn` file in the folder of the entry scene.
   * If the scripts ask for more than one scene in a frame, the last valid scene loads.
   */
  change(path: ScenePath): void;
  setShadowMarkers(entity: Entity, patch: ShadowMarkerPatch): void;
}
