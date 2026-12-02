import { Component } from "../../../../../sdk";

/** Moves its entity when the scene gives the start position. */
export class StartPosition extends Component {
  set startX(value: number) {
    this.transform2d.x = value;
  }
}
