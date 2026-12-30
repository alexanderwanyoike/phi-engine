import { Component, type Transform3D } from "phi-engine/scene";

import { bone } from "./bone";

/**
 * Puts the x position of the bone in its x position in each fixed step. In each frame, it puts the
 * x position of a transform that it kept from its start in its y position, and the world x
 * position of the bone in its z position.
 */
export class BoneReader extends Component {
  private kept: Transform3D | null = null;

  override onStart(): void {
    this.kept = bone(this.scene).transform3d;
  }

  override onFixedUpdate(): void {
    this.transform3d.x = bone(this.scene).transform3d.x;
  }

  override onUpdate(_dt: number): void {
    this.transform3d.y = this.kept?.x ?? -1;
    this.transform3d.z = bone(this.scene).worldTransform3d.position.x;
  }
}
