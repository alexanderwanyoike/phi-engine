import type { EngineOutputBus } from '../runtime/EngineOutputBus';
import type { SoundName } from './SoundName';

export class AudioService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  play(sound: SoundName): void {
    this.bus?.playSound(sound);
  }
}
