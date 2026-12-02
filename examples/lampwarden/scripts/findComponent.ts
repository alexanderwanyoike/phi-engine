import type { Component, ComponentConstructor, SceneAccessor } from 'phi-engine/scene';

/** Finds a component that the scene must have. */
export function findComponent<T extends Component>(
  scene: SceneAccessor,
  type: ComponentConstructor<T>,
): T {
  const [component] = scene.findAllWith(type);
  if (!component) {
    throw new Error(`The scene needs a ${type.name} component`);
  }
  return component;
}
