import { Component } from "phi-engine/scene";

import { bone } from "./bone";
import { syncCount, updateCount } from "./updateCounts";

/**
 * Puts the update counts of the bone in its x position and of the entity Other in its y position,
 * and the count of the 3D transforms that the scripts sent for the bone in its z position.
 */
export class UpdateWatch extends Component {
  override onUpdate(_dt: number): void {
    const other = this.scene.findByName("Other");
    this.transform3d.x = updateCount(bone(this.scene).id);
    this.transform3d.y = other ? updateCount(other.id) : -1;
    this.transform3d.z = syncCount(bone(this.scene).id);
  }
}
