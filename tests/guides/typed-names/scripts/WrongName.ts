import { Input, Press } from 'phi-engine/input';
import { Component } from 'phi-engine/scene';

/** The wrong name of the guide. No scene uses it. The type check fails if TypeScript accepts it. */
export class WrongName extends Component {
  private jumpUsed = false;

  override onFixedUpdate(): void {
    // @ts-expect-error The action has the name jump.
    // #region wrong-name
    if (Input.action('jmup', Press.WasPressed)) this.jumpUsed = false;
    // #endregion wrong-name
  }
}
