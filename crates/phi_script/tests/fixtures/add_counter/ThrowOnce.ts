import { Component } from "../../../../../sdk";

/** Causes an error the first time that it starts. */
export class ThrowOnce extends Component {
  private static hasThrown = false;

  override onStart(): void {
    if (ThrowOnce.hasThrown) return;
    ThrowOnce.hasThrown = true;
    throw new Error("This error is part of the test");
  }
}
