// Runs with `bun`: checks MarkerCallbacks directly, outside the engine.
import type { MarkerEventWire } from '../../../../../sdk/runtime/AnimationWire';
import { MarkerCallbacks } from '../../../../../sdk/runtime/MarkerCallbacks';
import type { Component } from '../../../../../sdk/scene/Component';
import type { Entity } from '../../../../../sdk/scene/Entity';

/** A component with only the entity that the callbacks read. */
function owner(): { component: Component; entity: { isAlive: boolean } } {
  const entity = { isAlive: true };
  return { component: { entity } as unknown as Component, entity };
}

const animator = { id: 7, isAlive: true };
const event = (name: string): MarkerEventWire => ({
  id: animator.id,
  name,
  clip: 'Punch',
  clip_file: 'assets/models/fighter.glb',
  layer: null,
  time: 0.25,
  weight: 1,
});

const log: string[] = [];
const callbacks = new MarkerCallbacks();
const callHook = (_: Component, run: () => void): void => run();
const isLeaving = (entity: { isAlive: boolean }): boolean => !entity.isAlive;
const first = owner();
const second = owner();
const third = owner();
const body = animator as unknown as Entity;

callbacks.add(body, 'contact', first.component, () => log.push('first'));
callbacks.add(body, 'contact', second.component, () => log.push('second'));
callbacks.add(body, 'contact', first.component, (marker) => {
  log.push(`first again, frozen ${Object.isFrozen(marker)}, ${marker.clipFile}`);
  callbacks.add(body, 'contact', third.component, () => log.push('third'));
});
callbacks.dispatch([event('contact')], callHook, isLeaving);
log.push('next step');
callbacks.dispatch([event('contact')], callHook, isLeaving);

log.push('second dies');
second.entity.isAlive = false;
callbacks.dispatch([event('contact')], callHook, isLeaving);

log.push('third leaves');
second.entity.isAlive = true;
callbacks.removeOwner(third.component);
callbacks.dispatch([event('contact')], callHook, isLeaving);

log.push('the animator dies in a callback');
callbacks.add(body, 'hit', first.component, () => log.push('hit'));
callbacks.add(body, 'contact', second.component, () => {
  log.push('second kills');
  animator.isAlive = false;
});
callbacks.dispatch([event('contact'), event('hit')], callHook, isLeaving);

log.push('the animator leaves');
animator.isAlive = true;
callbacks.removeAnimator(animator.id);
callbacks.dispatch([event('contact'), event('hit')], callHook, isLeaving);
console.log(JSON.stringify(log));
