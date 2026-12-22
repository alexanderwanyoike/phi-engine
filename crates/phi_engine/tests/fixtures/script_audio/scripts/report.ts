import type { Component } from 'phi-engine/scene';

/** Spawns an entity whose name is the label and the values as JSON, for the Rust test. */
export function report(component: Component, label: string, values: object): void {
  component.scene.spawn({ name: `${label} ${JSON.stringify(values)}` });
}
