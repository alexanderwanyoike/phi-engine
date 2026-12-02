import { Component } from "../../../../../sdk";

/** Puts the number of times that the scripts made it in x, and started it in y. */
export class AddCounter extends Component {
  private static made = 0;
  private static started = 0;

  constructor() {
    super();
    AddCounter.made += 1;
  }

  override onStart(): void {
    AddCounter.started += 1;
  }

  override onUpdate(_dt: number): void {
    this.transform2d.x = AddCounter.made;
    this.transform2d.y = AddCounter.started;
  }
}
