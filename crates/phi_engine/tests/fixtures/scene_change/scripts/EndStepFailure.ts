import { Component } from 'phi-engine/scene';

/** Makes the step that ends the scene fail before the runtime gets it. */
export class EndStepFailure extends Component {
  override onStart(): void {
    const bridge = globalThis as typeof globalThis & { __phiStep: (payload: string) => string };
    const step = bridge.__phiStep;
    bridge.__phiStep = (payload) => {
      if (JSON.parse(payload).phase !== 'end_scene') return step(payload);
      bridge.__phiStep = step;
      throw new Error('the end step failed');
    };
  }
}
