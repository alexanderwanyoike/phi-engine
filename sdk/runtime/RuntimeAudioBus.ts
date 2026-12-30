import type { AudioBus } from '../audio/AudioBus';
import type { AudioBusName } from '../audio/AudioBusName';
import type { FadeOptions } from '../audio/FadeOptions';
import type { StopOptions } from '../audio/StopOptions';
import type { AudioBusWire } from './AudioWire';
import type { AudioCommands } from './AudioCommands';
import { checkFade, checkStop, checkVolume } from './checkAudioValues';
import { describe } from './describe';

export class RuntimeAudioBus implements AudioBus {
  #volume: number;

  #muted: boolean;

  constructor(
    readonly name: AudioBusName,
    state: AudioBusWire,
    private readonly commands: Pick<AudioCommands, 'setBus' | 'stopBus'>,
  ) {
    this.#volume = state.volume;
    this.#muted = state.muted;
  }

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
      throw new TypeError(`AudioBus.muted needs true or false. It got ${describe(muted)}.`);
    }
    this.commands.setBus({ bus: this.name, muted, seconds: 0 });
    this.#muted = muted;
  }

  /** The getter gives the start of the fade until the next step. */
  fadeTo(volume: number, options: FadeOptions): void {
    this.setVolume(volume, checkFade('AudioBus.fadeTo', volume, options));
  }

  stopAll(options?: StopOptions): void {
    this.commands.stopBus(this.name, checkStop('AudioBus.stopAll', options));
  }

  private setVolume(volume: number, seconds: number): void {
    this.commands.setBus({ bus: this.name, volume, seconds });
    if (seconds === 0) this.#volume = volume;
  }
}
