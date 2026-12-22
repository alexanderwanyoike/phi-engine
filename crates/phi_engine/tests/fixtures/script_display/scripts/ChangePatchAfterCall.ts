import { Component } from 'phi-engine/scene';
import { Display } from 'phi-engine/settings';

/** Changes the objects of a patch after the call, as a script that uses one object again does. */
export class ChangePatchAfterCall extends Component {
  override onStart(): void {
    const size = { width: 640, height: 360 };
    Display.apply({ size });
    size.width = 0;
  }
}
