import { Component } from 'phi-engine/scene';

/** Spawns a joint with no body above it. */
export class LooseJoint extends Component {
  override onStart(): void {
    this.scene.spawn({
      name: 'Loose',
      transform3d: {},
      body: { kind: 'dynamic' },
      joint: { kind: 'fixed' },
    });
  }
}
