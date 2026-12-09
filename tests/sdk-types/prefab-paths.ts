import type { Entity, PrefabPath, SceneAccessor } from 'phi-engine/scene';
import type { GameNames } from 'phi-engine/game';

declare module 'phi-engine/game' {
  interface GameNames {
    prefabs: 'prefabs/room.pfb';
  }
}

declare const scene: SceneAccessor;
declare const parent: Entity;

const generatedPath: GameNames['prefabs'] = 'prefabs/room.pfb';
const path: PrefabPath = generatedPath;
const root: Entity = scene.spawnPrefab(path, {
  parent,
  name: 'room',
  tag: 'level',
  transform2d: { x: 9 },
  transform3d: { y: 3 },
});
root.findChild('leaf');

// @ts-expect-error This prefab does not belong to the game.
scene.spawnPrefab('prefabs/unknown.pfb');

// @ts-expect-error A prefab parent is an entity.
scene.spawnPrefab(path, { parent: 'room' });
