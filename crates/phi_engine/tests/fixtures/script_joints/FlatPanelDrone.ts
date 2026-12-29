import { Vector2 } from 'phi-engine/math';
import { Joint2D } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';

/** The 2D form of `PanelDrone`. */
export class FlatPanelDrone extends Component {
  private panel: Entity | null = null;

  private steps = 0;

  override onStart(): void {
    const drone = this.scene.spawn({
      name: 'Drone',
      transform2d: { y: 4 },
      body: { kind: 'kinematic' },
      children: [
        {
          name: 'Panel',
          transform2d: { x: 0.5 },
          body: { kind: 'dynamic' },
          collider2d: { shape: { kind: 'rectangle', halfExtents: new Vector2(0.4, 0.05) } },
          joint: { kind: 'hinge', anchor: new Vector2(-0.5, 0), limitsDegrees: [-60, 10] },
        },
      ],
    });
    this.panel = drone.findChild('Panel');
  }

  override onFixedUpdate(): void {
    this.steps += 1;
    const joint = this.panel?.get(Joint2D);
    if (joint && this.steps > 240) joint.enabled = false;
  }
}
