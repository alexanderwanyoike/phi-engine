import type { AssetState } from '../assets/AssetState';
import type { AssetsService, PreloadPath } from '../assets/AssetsService';
import type { AnimationModelWire } from './AnimationWire';
import type { AssetStateWire } from './AssetStateWire';
import type { EngineOutputBus } from './EngineOutputBus';

function checkedPath(value: unknown, operation: 'preload' | 'isReady' | 'state'): string {
  if (typeof value === 'string') {
    const parts = value.split('/');
    const canonical = parts.every((part) => part !== '' && part !== '.' && part !== '..');
    const asset =
      value.startsWith('assets/') &&
      /\/[^/]+\.(glb|gltf|png|jpg|jpeg|wav|ogg|vfx|mat|ktx2)$/i.test(value) &&
      !value.includes('#');
    const prefab = value.startsWith('prefabs/') && /\/[^/]+\.pfb$/.test(value);
    if (
      canonical &&
      !value.includes('\\') &&
      !value.includes(':') &&
      !value.includes('\0') &&
      (asset || prefab)
    )
      return value;
  }
  throw new Error(
    `Assets.${operation} needs an asset or prefab path, such as assets/images/hero.png. It got ${String(value)}.`,
  );
}

const Unknown: AssetState = Object.freeze({ state: 'unknown' });
const Loading: AssetState = Object.freeze({ state: 'loading' });
const Ready: AssetState = Object.freeze({ state: 'ready' });

class AssetBridge implements AssetsService {
  private bus: Pick<EngineOutputBus, 'preloadAssets'> | null = null;

  private readonly states = new Map<string, AssetStateWire>();

  private animationModels = new Map<string, AnimationModelWire>();

  attach(bus: Pick<EngineOutputBus, 'preloadAssets'>): void {
    this.bus = bus;
    this.states.clear();
    this.animationModels.clear();
  }

  sync(changes: readonly AssetStateWire[]): void {
    for (const entry of changes) this.states.set(entry.path, entry);
  }

  syncAnimationModels(models: Readonly<Record<string, AnimationModelWire>> | null): void {
    if (models) this.animationModels = new Map(Object.entries(models));
  }

  assetState(path: string): AssetStateWire | undefined {
    return this.states.get(path);
  }

  animationModel(path: string): AnimationModelWire | undefined {
    return this.animationModels.get(path);
  }

  preload(paths: readonly PreloadPath[]): void {
    if (!Array.isArray(paths)) {
      throw new Error(
        `Assets.preload needs an array of asset or prefab paths, such as ['assets/images/hero.png']. It got ${String(paths)}.`,
      );
    }
    const checked = Array.from(paths, (path) => checkedPath(path, 'preload'));
    this.bus?.preloadAssets(checked);
  }

  knowsPrefab(path: unknown): boolean {
    return (
      typeof path === 'string' &&
      path.startsWith('prefabs/') &&
      path.endsWith('.pfb') &&
      this.states.has(path)
    );
  }

  isReady(path: PreloadPath): boolean {
    return this.states.get(checkedPath(path, 'isReady'))?.state === 'ready';
  }

  state(path: PreloadPath): AssetState {
    const entry = this.states.get(checkedPath(path, 'state'));
    if (!entry) return Unknown;
    if (entry.state === 'failed') return Object.freeze({ state: 'failed', reason: entry.error });
    return entry.state === 'ready' ? Ready : Loading;
  }
}

export const assetBridge = new AssetBridge();
