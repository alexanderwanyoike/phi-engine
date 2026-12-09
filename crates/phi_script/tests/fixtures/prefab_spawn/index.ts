import { registerComponents } from 'phi-engine/scene';
import type { GameNames } from 'phi-engine/game';
import { PhysicsPrefab } from './PhysicsPrefab';
import { BuildPrefab } from './BuildPrefab';
import { Marker } from './Marker';
import { RejectPrefab } from './RejectPrefab';
import { RetryPrefab } from './RetryPrefab';
import { SeparateProps } from './SeparateProps';
import { OverrideRotation } from './OverrideRotation';
import { CancelPendingPrefab } from './CancelPendingPrefab';
import { KeepPendingPrefab } from './KeepPendingPrefab';
import { RejectPrefabOptions } from './RejectPrefabOptions';
import { RestoreExistingChild } from './RestoreExistingChild';

declare module 'phi-engine/game' {
  interface GameNames {
    prefabs: 'prefabs/room.pfb';
  }
}

registerComponents({ PhysicsPrefab, BuildPrefab, Marker, RejectPrefab, RetryPrefab, SeparateProps, OverrideRotation, CancelPendingPrefab, KeepPendingPrefab, RejectPrefabOptions, RestoreExistingChild });

const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = bridge.__phiStep;
let accepted = false;
bridge.__phiStep = (payload) => {
  const data = JSON.parse(payload) as {
    prefabs?: Partial<Record<GameNames['prefabs'], unknown>> | null;
    last_step_failed: boolean;
  };
  if (!accepted || data.last_step_failed) {
    if (!data.prefabs?.['prefabs/room.pfb']) throw new Error('the prefab library is absent');
  } else if (data.prefabs !== null) {
    throw new Error('the accepted prefab library was sent again');
  }
  const result = step(payload);
  accepted = true;
  const commands = JSON.parse(result) as { op: string; local_ids?: number[]; id?: number }[];
  const spawns = commands.filter((command) => command.op === 'spawn_prefab');
  for (const spawn of spawns) {
    if (commands.some((command) => command.op === 'spawn') ||
        !spawn.local_ids?.every((id) => commands.some((command) => command.op === 'sync_entity' && command.id === id))) {
      throw new Error('the prefab command does not contain one tree and all entity syncs');
    }
  }
  return result;
};
