import type { Entity, PrefabPath, SceneAccessor } from 'phi-engine/scene';

declare module 'phi-engine/game' {
  interface GameNames {
    prefabs: 'prefabs/room.pfb';
  }
}

declare const scene: SceneAccessor;
declare const parent: Entity;

const path: PrefabPath = 'prefabs/room.pfb';
const root: Entity = scene.spawnPrefab(path, {
  parent,
  name: 'room',
  tag: 'level',
  transform2d: { x: 9 },
  transform3d: { y: 3 },
});
void root;

// @ts-expect-error This prefab does not belong to the game.
scene.spawnPrefab('prefabs/unknown.pfb');

// @ts-expect-error A prefab parent is an entity.
scene.spawnPrefab(path, { parent: 'room' });
