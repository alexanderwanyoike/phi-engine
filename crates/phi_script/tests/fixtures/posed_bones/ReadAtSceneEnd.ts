import { Component, Scene, type Entity } from "phi-engine/scene";

import { bone } from "./bone";

/** When its z position becomes 1, changes the scene, and its end checks the bone with no read before. */
export class ReadAtSceneEnd extends Component {
  private target: Entity | null = null;

  override onStart(): void {
    this.target = bone(this.scene);
  }

  override onUpdate(_dt: number): void {
    if (this.transform3d.z === 1) Scene.change("scenes/next.scn");
  }

  override onDestroy(): void {
    const x = this.target?.transform3d.x;
    if (x !== 5) throw new Error(`The scene end read the bone at x = ${x}, not at x = 5.`);
  }
}
