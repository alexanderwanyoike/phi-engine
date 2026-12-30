import { registerComponents } from 'phi-engine/scene';
import { BodyClassReporter } from './BodyClassReporter';
import { HeldBody } from './HeldBody';
import { OldBodyName } from './OldBodyName';
import { PlacePrefabs } from './PlacePrefabs';
import { SpawnBodies } from './SpawnBodies';

declare module 'phi-engine/game' {
  interface GameNames {
    prefabs: 'prefabs/body.pfb';
  }
}

registerComponents({ BodyClassReporter, HeldBody, OldBodyName, PlacePrefabs, SpawnBodies });
