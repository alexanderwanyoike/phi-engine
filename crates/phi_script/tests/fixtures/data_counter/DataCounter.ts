import { Component } from "../../../../../sdk";

/** Puts the number of times that Rust sent the full data of an entity in its x position. */
export class DataCounter extends Component {
  static received = 0;

  override onUpdate(_dt: number): void {
    this.transform2d.x = DataCounter.received;
  }
}
