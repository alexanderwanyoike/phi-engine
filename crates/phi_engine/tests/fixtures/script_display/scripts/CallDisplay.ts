import { Component, Scene } from 'phi-engine/scene';
import { Display, Settings, type DisplayPatch } from 'phi-engine/settings';
import { errorOf } from './errorOf';
import { report } from './report';

interface Call {
  readonly call: 'apply' | 'confirm' | 'revert' | 'save' | 'reset' | 'next' | 'fail';
  readonly patch?: DisplayPatch;
  readonly options?: { readonly confirmSeconds?: number };
}

const CALLS = {
  apply: ({ patch, options }: Call) => Display.apply(patch ?? {}, options),
  confirm: () => Display.confirm(),
  revert: () => Display.revert(),
  save: () => Settings.save(),
  reset: () => Settings.reset(),
  next: () => Scene.change('scenes/next.scn'),
};

/** Makes the calls of each frame, and reports their errors and the display after them. */
export class CallDisplay extends Component {
  frames: readonly (readonly Call[])[] = [];

  private frame = 0;

  override onUpdate(): void {
    const calls = this.frames[this.frame] ?? [];
    this.frame += 1;
    const errors = calls.flatMap((call) => {
      if (call.call === 'fail') throw new Error('This step fails.');
      return errorOf(() => CALLS[call.call as keyof typeof CALLS](call)) ?? [];
    });
    const { change, current, windowMonitor, modes } = Display;
    report(this, `frame ${this.frame}`, { errors, change, current, windowMonitor, modes });
  }
}
