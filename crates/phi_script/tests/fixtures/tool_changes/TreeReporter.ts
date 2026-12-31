import { Component, type Entity } from "phi-engine/scene";

function childNames(parent: Entity | null): number {
  const children = parent?.children.filter((child) => child.parent === parent) ?? [];
  return Number(children.map((child) => child.name).join(""));
}

/**
 * Puts these values in its own transform: the names of the children of "8" in x, those of "9" in
 * y, the name of the parent of "1" (0 for a root) in z, and 1 in the rotation when the scripts see
 * "1" as visible in its tree. Each name is a digit, so the children 1, 2 and 3 give 123.
 */
export class TreeReporter extends Component {
  override onUpdate(_dt: number): void {
    const lamp = this.scene.findByName("1");
    this.transform2d.x = childNames(this.scene.findByName("8"));
    this.transform2d.y = childNames(this.scene.findByName("9"));
    this.transform2d.z = Number(lamp?.parent?.name ?? 0);
    this.transform2d.rotation = lamp?.isVisibleInTree ? 1 : 0;
  }
}
