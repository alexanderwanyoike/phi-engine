import { PostProcess } from "phi-engine/render";
import { Component } from "phi-engine/scene";

export class VignettePicker extends Component {
  onStart(): void {
    PostProcess.set({ vignette: 0 });
  }
}
