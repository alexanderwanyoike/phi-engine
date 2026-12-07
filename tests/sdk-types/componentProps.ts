import type { Entity, SceneAccessor } from 'phi-engine/scene';
import { Lamp } from './Lamp';

export function addLamp(target: Entity, other: Entity): Lamp {
  target.addComponent(Lamp, { brightness: 2 });
  // @ts-expect-error Phi sets the entity of a component, so the props of addComponent() cannot.
  return target.addComponent(Lamp, { entity: other });
}

export function spawnLamp(scene: SceneAccessor, other: Entity): Entity {
  scene.spawn({ components: [{ type: Lamp, props: { brightness: 2 } }] });
  return scene.spawn({
    // @ts-expect-error Phi sets the entity of a component, so the props of a blueprint cannot.
    components: [{ type: Lamp, props: { entity: other } }],
  });
}
