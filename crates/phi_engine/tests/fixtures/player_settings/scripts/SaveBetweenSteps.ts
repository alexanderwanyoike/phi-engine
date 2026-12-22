import { Component } from 'phi-engine/scene';
import { Settings } from 'phi-engine/settings';
import { errorOf } from './errorOf';
import { report } from './report';

type Bridge = typeof globalThis & { __phiStep: (payload: string) => string };

/** Reports the errors of Settings calls after its first step, as code after an `await` makes them. */
export class SaveBetweenSteps extends Component {
  private errors: string[] | null = null;

  override onStart(): void {
    const bridge = globalThis as Bridge;
    const step = bridge.__phiStep;
    bridge.__phiStep = (payload) => {
      bridge.__phiStep = step;
      const commands = step(payload);
      this.errors = [
        errorOf(() => {
          Settings.textScale = 2;
        }),
        errorOf(() => Settings.save()),
        errorOf(() => Settings.reset()),
      ];
      return commands;
    };
  }

  override onUpdate(): void {
    if (this.errors) {
      const { textScale, saveState } = Settings;
      report(this, 'between', { errors: this.errors, textScale, state: saveState });
    }
  }
}
