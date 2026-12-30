import type { PrefabPath } from '../scene/PrefabPath';
import type { AssetPath } from './AssetPath';
import type { AssetState } from './AssetState';

export type PreloadPath = [AssetPath, PrefabPath][number];

export interface AssetsService {
  /**
   * Hold the game until these files and the assets of these prefabs finish loading. A material
   * also waits for its shaders and images, and an effect file waits for its images.
   */
  preload(paths: readonly PreloadPath[]): void;

  /**
   * Give the readiness of the file or prefab at the start of this script step. A failed file is
   * not ready until a save fixes it, so a script that waits for `isReady` also checks `state` for
   * `failed`.
   */
  isReady(path: PreloadPath): boolean;

  /**
   * Give the load of the file or prefab at the start of this script step.
   * `unknown` means that Phi has not started to load it. A material or an effect file is
   * `loading` until its images are ready, and fails with the reason of a failed image.
   */
  state(path: PreloadPath): AssetState;
}
