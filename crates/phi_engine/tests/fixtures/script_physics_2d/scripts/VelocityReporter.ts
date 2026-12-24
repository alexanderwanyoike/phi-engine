import { Body2D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Puts the velocities of its body in "Report" as x, y and rotation. */
export class VelocityReporter extends Component {
  override onUpdate(): void {
    const report = this.scene.findByName('Report');
    const body = this.get(Body2D);
    if (!report || !body) throw new Error('The scene needs "Report" and a 2D body.');
    const { x, y } = body.linearVelocity;
    report.transform2d.x = x;
    report.transform2d.y = y;
    report.transform2d.rotation = body.angularVelocity;
  }
}
