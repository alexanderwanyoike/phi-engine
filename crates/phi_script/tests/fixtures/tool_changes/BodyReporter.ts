import { Body2D } from "phi-engine/physics";
import { Component } from "phi-engine/scene";

/** Puts 1 in its x position while the body that it kept is dynamic, and 0 when it is not. */
export class BodyReporter extends Component {
  private body: Body2D | null = null;

  override onStart(): void {
    this.body = this.get(Body2D);
  }

  override onUpdate(_dt: number): void {
    this.transform2d.x = this.body?.kind === "dynamic" ? 1 : 0;
  }
}
