import type { EngineOutputBus } from '../runtime/EngineOutputBus';

import type { PostProcessPatch } from './PostProcessPatch';

export class PostProcessService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  set(patch: PostProcessPatch): void {
    this.bus?.setPostProcess(patch);
  }
}
