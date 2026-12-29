import { Vector3 } from 'phi-engine/math';
import { Joint3D } from 'phi-engine/physics';
import { Component, type Entity } from 'phi-engine/scene';

/** Spawns a drone with a panel on a hinge and breaks the hinge after 240 steps. */
export class PanelDrone extends Component {
  private panel: Entity | null = null;

  private steps = 0;

  override onStart(): void {
    const drone = this.scene.spawn({
      name: 'Drone',
      transform3d: { y: 4 },
      body: { kind: 'kinematic' },
      children: [
        {
          name: 'Panel',
          transform3d: { x: 0.5 },
          body: { kind: 'dynamic' },
          collider3d: { shape: { kind: 'box', halfExtents: new Vector3(0.4, 0.05, 0.2) } },
          joint: {
            kind: 'hinge',
            anchor: new Vector3(-0.5, 0, 0),
            axis: new Vector3(0, 0, 1),
            limitsDegrees: [-60, 10],
          },
        },
      ],
    });
    this.panel = drone.findChild('Panel');
  }

  override onFixedUpdate(): void {
    this.steps += 1;
    const joint = this.panel?.get(Joint3D);
    if (joint && this.steps > 240) joint.enabled = false;
  }
}
