import { Component } from '../scene/Component';
import { nearestField } from './nearestField';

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
  'onContactEnter',
  'onContactExit',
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

function componentFields(instance: Component): string[] {
  const seen = new Set(engineMembers);
  const fields: string[] = [];
  let owner: object | null = instance;
  while (owner && owner !== Component.prototype) {
    for (const field of Object.getOwnPropertyNames(owner)) {
      if (!seen.has(field)) {
        seen.add(field);
        const descriptor = Object.getOwnPropertyDescriptor(owner, field);
        if (descriptor?.set || (owner === instance && descriptor?.writable)) fields.push(field);
      }
    }
    owner = Reflect.getPrototypeOf(owner);
  }
  return fields.sort();
}

export function checkComponentFields(
  call: ComponentPropsCall,
  name: string,
  entity: string,
  instance: Component,
  props: object,
  source?: string,
): void {
  const fields = componentFields(instance);
  const key = Object.keys(props).find((prop) => !fields.includes(prop));
  if (key === undefined) return;
  const nearest = nearestField(key, fields);
  const location = source ? `${call} ${source}` : call;
  const example = fields[0];
  let suggestion = ' Use empty props, {}.';
  if (nearest) {
    suggestion = ` Did you mean '${nearest}'?`;
  } else if (example) {
    suggestion = ` Use a declared field, such as '${example}', or empty props, {}.`;
  }
  throw new TypeError(
    `${location}: Entity '${entity}', component '${name}' has no field '${key}'.${suggestion}`,
  );
}
