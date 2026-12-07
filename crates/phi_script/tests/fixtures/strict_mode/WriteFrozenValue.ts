import { Component } from "phi-engine/scene";

const limits: { speed: number } = Object.freeze({ speed: 1 });

// Outside a class, so that the write shows the mode of the bundle (docs/SCRIPTING.md,
// "Strict mode").
function changeSpeed(): void {
  limits.speed = 2;
}

/** Sets x to 1 for a TypeError, because the error message of the host does not give the type. */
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
