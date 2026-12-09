import { Quaternion } from "phi-engine/math";
import { Component } from "phi-engine/scene";

/** Spawns an entity named "turned" with the four numbers of `rotation`. */
export class SpawnTurned extends Component {
  public rotation: number[] = [];

  override onStart(): void {
    const [x, y, z, w] = this.rotation;
    this.scene.spawn({ name: "turned", transform3d: { rotation: new Quaternion(x, y, z, w) } });
  }
}
