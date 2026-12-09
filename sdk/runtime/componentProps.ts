import { Component } from '../scene/Component';

// Optional hooks and instance fields are not members of the JavaScript prototype.
const engineMembers = new Set([
  ...Object.getOwnPropertyNames(Component.prototype),
  '__proto__',
  'entity',
  'scene',
  'interfaceElements',
  'onStart',
  'onFixedUpdate',
  'onUpdate',
  'onTriggerEnter',
  'onTriggerExit',
  'onDestroy',
]);

export type ComponentPropsCall =
  'entity.addComponent()' | 'scene.spawn()' | 'scene.spawnPrefab()' | 'scene load';

export function checkComponentProps(call: ComponentPropsCall, name: string, props: object): void {
  const key = Object.keys(props).find((prop) => engineMembers.has(prop));
  if (key !== undefined) {
    throw new TypeError(
      `${call}: Component '${name}' cannot set engine member '${key}'. Use a game-defined setting, such as { speed: 2 } on a component with a speed field.`,
    );
  }
}
