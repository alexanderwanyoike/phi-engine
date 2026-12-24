import type { Entity, Scene } from 'phi-engine/scene';

export function find(scene: Scene, name: string): Entity {
  const entity = scene.findByName(name);
  if (!entity) throw new Error(`The scene has no ${name}.`);
  return entity;
}
