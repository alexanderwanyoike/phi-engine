import type { AudioBus } from '../audio/AudioBus';
import type { AudioBusName } from '../audio/AudioBusName';
import type { FadeOptions } from '../audio/FadeOptions';
import type { StopOptions } from '../audio/StopOptions';
import type { AudioBusWire } from './AudioWire';
import type { AudioCommands } from './AudioCommands';

export class RuntimeAudioBus implements AudioBus {
  #volume: number;

  #muted: boolean;

  constructor(
    readonly name: AudioBusName,
    state: AudioBusWire,
    private readonly commands: AudioCommands,
  ) {
    this.#volume = state.volume;
    this.#muted = state.muted;
  }

  /** Takes the state of the step. */
  sync(state: AudioBusWire): void {
    this.#volume = state.volume;
    this.#muted = state.muted;
  }

  get volume(): number {
    return this.#volume;
  }

  set volume(volume: number) {
    this.fadeTo(volume, { seconds: 0 });
  }

  get muted(): boolean {
    return this.#muted;
  }

  set muted(muted: boolean) {
    this.commands.setBus({ bus: this.name, muted, seconds: 0 });
    this.#muted = muted;
  }

  /** The getter gives the start of the fade until the next step. */
  fadeTo(volume: number, options: FadeOptions): void {
    const { seconds } = options;
    this.commands.setBus({ bus: this.name, volume, seconds });
    if (seconds === 0) this.#volume = volume;
  }

  stopAll(options: StopOptions = {}): void {
    this.commands.stopBus(this.name, options.fadeSeconds ?? 0);
  }
}
