import { Component, registerComponents, Sprite2D } from "phi-engine/scene";

/** Spawns, changes and moves entities in a game that never sets `visible`. */
class ChangeWithNoHidden extends Component {
  override onUpdate(dt: number): void {
    this.transform2d.x += dt;
    const sprite = this.scene.spawn({ sprite2d: {} }).get(Sprite2D);
    if (sprite) sprite.emissive = 2;
    this.scene.spawnPrefab("prefabs/plain.pfb");
  }
}

registerComponents({ ChangeWithNoHidden });

const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
const step = bridge.__phiStep;
bridge.__phiStep = (payload) => {
  const commands = step(payload);
  if (payload.includes('"hidden"')) throw new Error("the step data has hidden");
  if (commands.includes('"hidden"')) throw new Error("the commands have hidden");
  return commands;
};
