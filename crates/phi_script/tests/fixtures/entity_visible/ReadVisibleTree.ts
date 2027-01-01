import { Component } from "phi-engine/scene";

function check(what: string, value: boolean, expected: boolean): void {
  if (value !== expected) throw new Error(`${what}: ${value}`);
}

/** Reads the tree in the phase of each write. Its z position becomes 1 when each read was right. */
export class ReadVisibleTree extends Component {
  override onStart(): void {
    const top = this.scene.spawn({ children: [{ name: "middle", children: [{ name: "leaf" }] }] });
    const shown = this.scene.spawn({});
    const leaf = top.findChild("leaf");
    if (!leaf) throw new Error("the tree has no leaf");
    check("a new leaf", leaf.isVisibleInTree, true);

    top.visible = false;
    check("the hidden entity", top.isVisibleInTree, false);
    check("a leaf below a hidden entity", leaf.isVisibleInTree, false);
    check("visible of that leaf", leaf.visible, true);

    leaf.setParent(shown);
    check("the leaf after a move to a shown parent", leaf.isVisibleInTree, true);
    leaf.setParent(top);
    check("the leaf after a move to a hidden parent", leaf.isVisibleInTree, false);

    top.visible = true;
    check("the leaf after its parent is shown", leaf.isVisibleInTree, true);
    this.transform2d.z = 1;
  }
}
