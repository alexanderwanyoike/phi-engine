import { Body2D, Body3D } from 'phi-engine/physics';
import { Component } from 'phi-engine/scene';

/** Puts the dimension of the body class of the entity "Subject" in x, and 0 for no body. */
export class BodyClassReporter extends Component {
  override onUpdate(): void {
    const subject = this.scene.findByName('Subject');
    if (subject?.get(Body2D)) this.transform2d.x = 2;
    else if (subject?.get(Body3D)) this.transform2d.x = 3;
    else this.transform2d.x = 0;
  }
}
