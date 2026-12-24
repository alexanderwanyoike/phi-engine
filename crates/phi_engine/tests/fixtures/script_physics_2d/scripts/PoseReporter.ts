import { Component, Sprite2D } from 'phi-engine/scene';

/** Changes a colour in each frame, and puts its pose in "Report". */
export class PoseReporter extends Component {
  override onUpdate(): void {
    const sprite = this.get(Sprite2D);
    const report = this.scene.findByName('Report');
    if (!report || !sprite) throw new Error('The scene needs "Report" and a sprite.');
    sprite.emissive += 0.01;
    report.transform2d.x = this.transform2d.x;
    report.transform2d.y = this.transform2d.y;
    report.transform2d.rotation = this.transform2d.rotation;
  }
}
