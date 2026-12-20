// Runs with `bun`: checks RuntimeWorld.callHook directly, outside the engine.
import { RuntimeWorld } from '../../../../../sdk/runtime/RuntimeWorld';
import { Component } from '../../../../../sdk/scene/Component';

class Plain extends Component {}

const world = new RuntimeWorld();
const outer = new Plain();
const inner = new Plain();
const seen: (string | null)[] = [];
const name = (component: Component | null): string | null =>
  component === outer
    ? 'outer'
    : component === inner
      ? 'inner'
      : component === null
        ? null
        : 'other';

seen.push(name(world.caller));
world.callHook(outer, () => {
  seen.push(name(world.caller));
  world.callHook(inner, () => seen.push(name(world.caller)));
  seen.push(name(world.caller));
  try {
    world.callHook(inner, () => {
      throw new Error('hook failed');
    });
  } catch {
    seen.push(name(world.caller));
  }
});
seen.push(name(world.caller));
try {
  world.callHook(outer, () => {
    throw new Error('outer hook failed');
  });
} catch {
  seen.push(name(world.caller));
}
console.log(JSON.stringify(seen));
