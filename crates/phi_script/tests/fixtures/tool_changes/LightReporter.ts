import { Component, PointLight } from "phi-engine/scene";

/** Puts 1 in its x position while it has a point light, and -1 when it has none. */
export class LightReporter extends Component {
  override onUpdate(_dt: number): void {
    this.transform2d.x = this.get(PointLight) === null ? -1 : 1;
  }
}
