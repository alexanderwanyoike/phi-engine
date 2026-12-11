import { Component, registerComponents, Transform2D, Transform3D } from "phi-engine/scene";

/** Sets x to 1 when the set throws a TypeError that names the transform, and to -1 if not. */
function report(component: Component, name: string, set: () => void): void {
  try {
    set();
    component.entity.transform2d.x = -1;
  } catch (error) {
    const named = error instanceof TypeError && error.message.includes(name);
    component.entity.transform2d.x = named ? 1 : -1;
  }
}

class ClearTransform3D extends Component {
  override onStart(): void {
    report(this, "transform3d", () => {
      this.entity.transform3d = undefined as unknown as Transform3D;
    });
  }
}

class ClearTransform2D extends Component {
  override onStart(): void {
    report(this, "transform2d", () => {
      this.entity.transform2d = undefined as unknown as Transform2D;
    });
  }
}

registerComponents({ ClearTransform3D, ClearTransform2D });
