import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { Settings as InterfaceSettings } from 'phi-engine/ui';
import { report } from './report';

/** Reports the text scale that a script gets in its first step. */
export class ReadTextScale extends Component {
  override onStart(): void {
    report(this, 'text scale', {
      settings: Settings.textScale,
      ui: InterfaceSettings.textScale,
    });
  }
}
