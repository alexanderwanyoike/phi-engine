import { Component, type Entity } from "phi-engine/scene";

/** Spawns a prefab with a hidden root and a hidden leaf, with and without changes. */
export class PrefabVisibility extends Component {
  override onStart(): void {
    const kept = this.spawn("kept");
    if (kept.visible || this.leaf(kept).visible) throw new Error("the prefab file hides both");
    const shown = this.spawn("shown", true);
    if (!shown.visible) throw new Error("the spawn option shows the root");
    this.leaf(shown).visible = true;
    this.spawn("shown later").visible = true;
  }

  private spawn(name: string, visible?: boolean): Entity {
    return this.scene.spawnPrefab("prefabs/lamp.pfb", { name, visible });
  }

  private leaf(root: Entity): Entity {
    const [leaf] = root.children;
    if (!leaf) throw new Error("the prefab has no leaf");
    return leaf;
  }
}
