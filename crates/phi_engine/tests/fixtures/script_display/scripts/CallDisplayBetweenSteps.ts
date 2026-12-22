import { Component } from 'phi-engine/scene';
import { Display } from 'phi-engine/settings';
import { errorOf } from './errorOf';
import { report } from './report';

type Bridge = typeof globalThis & { __phiStep: (payload: string) => string };

/** Reports the errors of Display calls after its first step, as code after an `await` makes them. */
export class CallDisplayBetweenSteps extends Component {
  private errors: (string | null)[] | null = null;

  override onStart(): void {
    const bridge = globalThis as Bridge;
    const step = bridge.__phiStep;
    bridge.__phiStep = (payload) => {
      bridge.__phiStep = step;
      const commands = step(payload);
      this.errors = [
        errorOf(() => Display.apply({ windowMode: 'borderless' })),
        errorOf(() => Display.confirm()),
        errorOf(() => Display.revert()),
      ];
      return commands;
    };
  }

  override onUpdate(): void {
    if (this.errors) report(this, 'between', { errors: this.errors, change: Display.change });
  }
}
