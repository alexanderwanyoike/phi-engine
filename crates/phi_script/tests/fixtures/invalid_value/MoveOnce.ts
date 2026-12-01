import { Component, Time } from "../../../../../sdk";

/** Moves only in frame 2, at the same time as the invalid number. */
export class MoveOnce extends Component {
  override onUpdate(_dt: number): void {
    if (Time.frame === 2) this.transform2d.x = 5;
  }
}
