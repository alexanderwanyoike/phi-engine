import type { PrefabPath } from '../scene/PrefabPath';
import type { AssetPath } from './AssetPath';

export type PreloadPath = [AssetPath, PrefabPath][number];

export interface AssetsService {
  /** Hold the game until these files and the assets of these prefabs finish loading. */
  preload(paths: readonly PreloadPath[]): void;

  /** Give the readiness of the file or prefab at the start of this script step. */
  isReady(path: PreloadPath): boolean;
}
