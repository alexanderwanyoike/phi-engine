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
  'onDestroy',
]);

export function checkComponentProps(name: string, props: object): void {
  const key = Object.keys(props).find((prop) => engineMembers.has(prop));
  if (key !== undefined) {
    throw new TypeError(`Component '${name}' cannot set engine member '${key}'.`);
  }
}
