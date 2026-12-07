import { Component } from "phi-engine/scene";

/** Destroys each entity with the "doomed" tag. */
export class TreeRemover extends Component {
  override onUpdate(_dt: number): void {
    for (const entity of this.scene.findByTag("doomed")) {
      entity.destroy();
    }
  }
}
