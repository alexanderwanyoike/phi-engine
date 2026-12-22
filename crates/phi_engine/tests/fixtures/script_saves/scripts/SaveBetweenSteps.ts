import { Component } from 'phi-engine/scene';
import { ProgressFile } from './progress';
import { report } from './report';
import { saveCallErrors } from './saveCallErrors';

type Bridge = typeof globalThis & { __phiStep: (payload: string) => string };

/** Reports the errors of SaveFile calls after its first step, as code after an `await` makes them. */
export class SaveBetweenSteps extends Component {
  private errors: string[] | null = null;

  override onStart(): void {
    const bridge = globalThis as Bridge;
    const step = bridge.__phiStep;
    bridge.__phiStep = (payload) => {
      bridge.__phiStep = step;
      const commands = step(payload);
      this.errors = saveCallErrors();
      return commands;
    };
  }

  override onUpdate(): void {
    if (this.errors) {
      report(this, 'between', { errors: this.errors, level: ProgressFile.load().level });
    }
  }
}
