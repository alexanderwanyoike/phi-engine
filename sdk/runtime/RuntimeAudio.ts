import type { AudioService } from '../audio/AudioService';
import type { EngineOutputBus } from './EngineOutputBus';
import type { SoundName } from '../audio/SoundName';

export class RuntimeAudio implements AudioService {
  private bus: EngineOutputBus | null = null;

  attach(bus: EngineOutputBus): void {
    this.bus = bus;
  }

  play(sound: SoundName): void {
    this.bus?.playSound(sound);
  }
}

export const runtimeAudio = new RuntimeAudio();
