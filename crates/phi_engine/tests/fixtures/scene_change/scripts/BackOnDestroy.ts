import { Component, Scene } from 'phi-engine/scene';

/** Asks for the first scene in onDestroy(), as a component does that ends a level when it goes. */
export class BackOnDestroy extends Component {
  override onDestroy(): void {
    Scene.change('scenes/first.scene.json');
  }
}
