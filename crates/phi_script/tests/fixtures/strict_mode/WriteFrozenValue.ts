import { Component } from "phi-engine/scene";

const limits: { speed: number } = Object.freeze({ speed: 1 });

// The code of a class body is always strict, so only a function outside the class shows the
// mode of the bundle.
function changeSpeed(): void {
  limits.speed = 2;
}

/**
 * Writes to a frozen value through a module-level function in each update. Sets x to 1 when
 * the write throws a TypeError, because the error message of the host does not give the type.
 */
export class WriteFrozenValue extends Component {
  override onUpdate(_dt: number): void {
    try {
      changeSpeed();
    } catch (error) {
      if (!(error instanceof TypeError)) throw error;
      this.transform2d.x = 1;
    }
  }
}
