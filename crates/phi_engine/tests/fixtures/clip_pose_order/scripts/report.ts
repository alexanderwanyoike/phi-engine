import type { Component } from 'phi-engine/scene';

/** The test reads each report from the name of a spawned entity. */
export function report(component: Component, value: object): void {
  component.scene.spawn({ name: JSON.stringify(value) });
}
