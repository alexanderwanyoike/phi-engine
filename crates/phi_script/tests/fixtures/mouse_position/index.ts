import { Input } from "phi-engine/input";
import { Component, registerComponents } from "phi-engine/scene";

class MouseReader extends Component {
  override onUpdate(): void {
    const position = Input.mousePosition();
    this.transform2d.x = position.x;
    this.transform2d.y = position.y;
  }
}

registerComponents({ MouseReader });
