import { PostProcess } from "phi-engine/render";
import { Component } from "phi-engine/scene";

export class InvalidVignettePicker extends Component {
  onStart() {
    const invalidValues = [-0.1, NaN, Infinity, Number.MAX_VALUE, "0.6", null, true, Symbol("vignette")];
    const invalidCases = invalidValues.map((value) => [value, String(value)]);
    invalidCases.push([Object.create(null), "object"]);
    for (const [value, description] of invalidCases) {
      try {
        PostProcess.set({ vignette: value });
      } catch (error) {
        if (
          error instanceof RangeError &&
          error.message.includes("PostProcess.set") &&
          error.message.includes(description) &&
          error.message.includes("0.14")
        ) {
          continue;
        }
        throw error;
      }
      throw new Error(`PostProcess.set accepted ${description}`);
    }
    let reads = 0;
    PostProcess.set({
      get vignette() {
        reads += 1;
        return reads === 1 ? 0.6 : -1;
      },
    });
    if (reads !== 1) throw new Error("PostProcess.set read the vignette again");
  }
}
