import type { AudioBus } from '../audio/AudioBus';
import type { AudioBusName } from '../audio/AudioBusName';
import type { FadeOptions } from '../audio/FadeOptions';
import type { StopOptions } from '../audio/StopOptions';
import type { AudioBusWire } from './AudioWire';
import type { AudioCommands } from './AudioCommands';
import { checkSeconds, checkVolume } from './checkAudioValues';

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
    checkVolume('AudioBus.volume', volume, 0.5);
    this.setVolume(volume, 0);
  }

  get muted(): boolean {
    return this.#muted;
  }

  set muted(muted: boolean) {
    if (typeof muted !== 'boolean') {
      throw new TypeError(`AudioBus.muted needs true or false. It got ${String(muted)}.`);
    }
    this.commands.setBus({ bus: this.name, muted, seconds: 0 });
    this.#muted = muted;
  }

  /** The getter gives the start of the fade until the next step. */
  fadeTo(volume: number, options: FadeOptions): void {
    const seconds = (options as FadeOptions | undefined)?.seconds;
    checkVolume('AudioBus.fadeTo', volume, 0.5);
    checkSeconds('AudioBus.fadeTo', 'a time', seconds, 0.5);
    this.setVolume(volume, seconds);
  }

  stopAll(options: StopOptions = {}): void {
    const fadeSeconds = options.fadeSeconds ?? 0;
    checkSeconds('AudioBus.stopAll', 'a fade time', fadeSeconds, 1);
    this.commands.stopBus(this.name, fadeSeconds);
  }

  private setVolume(volume: number, seconds: number): void {
    this.commands.setBus({ bus: this.name, volume, seconds });
    if (seconds === 0) this.#volume = volume;
  }
}
