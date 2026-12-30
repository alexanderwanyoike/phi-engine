import type { SceneAccessor } from 'phi-engine/scene';

/** Spawns an entity whose name is the report as JSON, so the Rust test can read it. */
export function report(scene: SceneAccessor, test: string, values: object): void {
  scene.spawn({ name: JSON.stringify({ test, ...values }) });
}
