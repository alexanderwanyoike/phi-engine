import { Component, registerComponents } from "phi-engine/scene";

/** Tells Rust which entity lost its scripts. */
class Reporter extends Component {
  /** The name of an entity to spawn at the start. */
  spawns = "";

  override onStart(): void {
    if (this.spawns !== "") {
      this.scene.spawn({ name: this.spawns, components: [{ type: Reporter }] });
    }
  }

  override onDestroy(): void {
    this.log(`destroyed ${this.entity.name}`);
  }
}

registerComponents({ Reporter });
