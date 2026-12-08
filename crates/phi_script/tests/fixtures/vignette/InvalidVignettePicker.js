import { PostProcess } from "phi-engine/render";
import { Component } from "phi-engine/scene";

export class InvalidVignettePicker extends Component {
  onStart() {
    for (const value of [-0.1, NaN, Infinity, Number.MAX_VALUE, "0.6", null, true, Symbol("vignette")]) {
      try {
        PostProcess.set({ vignette: value });
      } catch (error) {
        if (
          error instanceof RangeError &&
          error.message.includes("PostProcess.set") &&
          error.message.includes(String(value)) &&
          error.message.includes("0.14")
        ) {
          continue;
        }
        throw error;
      }
      throw new Error(`PostProcess.set accepted ${String(value)}`);
    }
    PostProcess.set({ vignette: 0.6 });
  }
}
