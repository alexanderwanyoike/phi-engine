import type { EngineOutputBus, SoundName } from './EngineOutputBus';

export class AudioService {
  private bus: EngineOutputBus | null = null;

  /** @internal */
  _attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  play(sound: SoundName): void {
    this.bus?.playSound(sound);
  }
}
