import { Component } from "../../../../../sdk";

/** Rejects a speed below zero. */
export class StrictSpeed extends Component {
  set speed(value: number) {
    if (value < 0) throw new Error("The speed must not be below zero");
  }
}
