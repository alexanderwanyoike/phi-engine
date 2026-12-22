import { Component } from 'phi-engine/scene';
import { Display, type DisplayPatch } from 'phi-engine/settings';

/** A patch with a JSON form of its own, which is not the patch that the call checks. */
class Preset implements DisplayPatch {
  readonly windowMode = 'borderless';

  toJSON(): object {
    return { windowMode: this.windowMode === 'borderless' ? 'fullscreen' : 'windowed' };
  }
}

export class ApplyPatchOfClass extends Component {
  override onStart(): void {
    Display.apply(new Preset());
  }
}
