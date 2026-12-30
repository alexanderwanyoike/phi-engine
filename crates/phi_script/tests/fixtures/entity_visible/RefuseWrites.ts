import { Component } from "phi-engine/scene";

function messageOf(write: () => void): string {
  try {
    write();
  } catch (error) {
    return String(error);
  }
  return "no error";
}

/** Logs the error of each wrong write of `visible`. */
export class RefuseWrites extends Component {
  override onStart(): void {
    const target = this.scene.spawn({});
    for (const value of [0, undefined, null, "no"]) {
      this.log(messageOf(() => {
        target.visible = value as unknown as boolean;
      }));
    }
    this.log(messageOf(() => this.scene.spawn({ visible: 1 as unknown as boolean })));
    const visible = "yes" as unknown as boolean;
    this.log(messageOf(() => this.scene.spawnPrefab("prefabs/lamp.pfb", { visible })));
    this.log(`still visible: ${target.visible}, entities: ${this.scene.entityCount()}`);
    target.destroy();
    this.log(messageOf(() => {
      target.visible = false;
    }).replace(String(target.id), "ID"));
  }
}
