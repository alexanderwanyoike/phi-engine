import type { EngineOutputBus } from './EngineOutputBus';
import { stepError } from './stepError';

/**
 * Gives the engine output only during a game step. Rust gets the commands of a step at its end,
 * so a command from a different time, such as after an `await`, would go away.
 */
export class StepBus {
  private output: EngineOutputBus | null = null;

  private inStep = false;

  attach(output: EngineOutputBus): void {
    this.output = output;
  }

  begin(): void {
    this.inStep = true;
  }

  end(): void {
    this.inStep = false;
  }

  /** The error names the `call`, such as `Settings.save()`. */
  outputFor(call: string): EngineOutputBus {
    if (!this.output || !this.inStep) {
      throw stepError(call);
    }
    return this.output;
  }
}

export const stepBus = new StepBus();
