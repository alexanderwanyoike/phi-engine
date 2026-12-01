import { Component, Input } from "../../../sdk";

export class Turntable extends Component {
  public speed = 1.5;

  override onFixedUpdate(dt: number): void {
    this.transform3d.rotY += Input.axis("turn") * this.speed * dt;
  }
}
