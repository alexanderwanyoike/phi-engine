import { Component } from "phi-engine/scene";
import { checkQuestions, readPress } from "./readPress";

export class FrameReader extends Component {
  override onStart(): void {
    checkQuestions();
  }

  override onUpdate(): void {
    readPress(this.transform2d);
  }
}
