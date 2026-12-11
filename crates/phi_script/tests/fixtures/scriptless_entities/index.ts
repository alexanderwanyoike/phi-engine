import { Component, registerComponents } from "phi-engine/scene";

/** Moves only its own entity, as a player does among level geometry. */
class Mover extends Component {
  override onUpdate(dt: number): void {
    this.transform3d.x += dt;
  }
}

/** A component with no hooks, so that each scripted entity costs the hook pass only its visit. */
class Idle extends Component {}

registerComponents({ Idle, Mover });
