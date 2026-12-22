import type { Component } from 'phi-engine/scene';

/** Spawns an entity whose name is the label and the values as JSON, for a test in Rust or in a browser. */
export function report(component: Component, label: string, values: object): void {
  component.scene.spawn({ name: `${label} ${JSON.stringify(values)}`, transform2d: {} });
}
