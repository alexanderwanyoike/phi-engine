import { Component, registerComponents } from 'phi-engine/scene';
import type { RuntimeWorld } from '../../../../../sdk/runtime/RuntimeWorld';

/** Throws when the runtime does not name `component` as the component that runs a hook. */
function expectCaller(component: Component, hook: string): void {
  // The scene of a component is the runtime world, which names the running component.
  const { caller } = component.scene as unknown as RuntimeWorld;
  if (caller !== component) {
    throw new Error(`${hook}: the caller is not the running component.`);
  }
}

class Probe extends Component {
  override onStart(): void {
    expectCaller(this, 'onStart');
    this.transform2d.x += 1;
  }

  override onFixedUpdate(): void {
    expectCaller(this, 'onFixedUpdate');
    this.scene.findByName('victim')?.destroy();
    expectCaller(this, 'onFixedUpdate after a nested onDestroy');
    this.transform2d.y += 1;
  }

  override onUpdate(): void {
    expectCaller(this, 'onUpdate');
    this.transform2d.rotation += 1;
  }

  override onTriggerEnter(): void {
    expectCaller(this, 'onTriggerEnter');
    this.transform2d.x += 10;
  }

  override onTriggerExit(): void {
    expectCaller(this, 'onTriggerExit');
    this.transform2d.x += 100;
  }

  override onContactEnter(): void {
    expectCaller(this, 'onContactEnter');
    this.transform2d.x += 1000;
  }

  override onContactExit(): void {
    expectCaller(this, 'onContactExit');
    this.transform2d.x += 10000;
  }

  override onDestroy(): void {
    expectCaller(this, 'onDestroy');
  }
}

/** A second component on the same entity, so each hook must switch the caller. */
class Other extends Component {
  override onStart(): void {
    expectCaller(this, 'onStart of Other');
  }

  override onFixedUpdate(): void {
    expectCaller(this, 'onFixedUpdate of Other');
  }

  override onDestroy(): void {
    expectCaller(this, 'onDestroy of Other');
  }
}

class Victim extends Component {
  override onDestroy(): void {
    expectCaller(this, 'onDestroy of Victim');
  }
}

registerComponents({ Probe, Other, Victim });
