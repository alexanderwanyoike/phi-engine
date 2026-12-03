import { Component, Scene } from 'phi-engine/scene';

/** Asks for the first scene in onDestroy(), as a boss that ends a level does. */
export class BackOnDestroy extends Component {
  override onDestroy(): void {
    Scene.change('scenes/first.scene.json');
  }
}
