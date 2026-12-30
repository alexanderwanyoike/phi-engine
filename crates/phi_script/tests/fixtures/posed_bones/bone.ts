import type { Entity, SceneAccessor } from "phi-engine/scene";

/** The bone that the Rust test poses. */
export function bone(scene: SceneAccessor): Entity {
  const found = scene.findByName("Bone");
  if (!found) throw new Error("The test needs the entity Bone.");
  return found;
}
