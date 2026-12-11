import { Component, registerComponents } from "phi-engine/scene";

/** Tells Rust which entity lost its scripts. */
class Reporter extends Component {
  override onDestroy(): void {
    this.log(`destroyed ${this.entity.name}`);
  }
}

registerComponents({ Reporter });
