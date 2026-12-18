import { Component, type Entity } from "phi-engine/scene";

/** Spawns an entity with the name "spawned", and puts its x position in its own z position. */
export class SpawnFollower extends Component {
  private spawned: Entity | null = null;

  override onStart(): void {
    this.spawned = this.scene.spawn({ name: "spawned", transform2d: {} });
  }

  override onUpdate(_dt: number): void {
    if (this.spawned !== null) this.transform2d.z = this.spawned.transform2d.x;
  }
}
