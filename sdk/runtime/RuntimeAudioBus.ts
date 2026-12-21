import type { AudioBus } from '../audio/AudioBus';
import type { AudioBusName } from '../audio/AudioBusName';
import type { AudioBusWire } from './AudioWire';
import type { AudioCommands } from './AudioCommands';

export class RuntimeAudioBus implements AudioBus {
  #volume: number;

  constructor(
    readonly name: AudioBusName,
    state: AudioBusWire,
    private readonly commands: AudioCommands,
  ) {
    this.#volume = state.volume;
  }

  /** Takes the state of the step. */
  sync(state: AudioBusWire): void {
    this.#volume = state.volume;
  }

  get volume(): number {
    return this.#volume;
  }

  set volume(volume: number) {
    this.commands.setBus({ bus: this.name, volume, seconds: 0 });
    this.#volume = Math.fround(volume);
  }
}
