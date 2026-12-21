import type { FadeOptions } from '../audio/FadeOptions';
import type { PlayingSound } from '../audio/PlayingSound';
import type { StopOptions } from '../audio/StopOptions';
import type { AudioCommands } from './AudioCommands';
import type { PlayingSoundWire } from './AudioWire';

export class RuntimePlayingSound implements PlayingSound {
  #volume: number;

  #playing = true;

  constructor(
    private readonly id: number,
    readonly bus: PlayingSound['bus'],
    volume: number,
    private readonly commands: AudioCommands,
  ) {
    this.#volume = volume;
  }

  /** Takes the state of the step. A sound that is not in the step data ended. */
  sync(state: PlayingSoundWire | undefined): void {
    this.#playing = state?.playing ?? false;
    if (state) this.#volume = state.volume;
  }

  get volume(): number {
    return this.#volume;
  }

  set volume(volume: number) {
    this.fadeTo(volume, { seconds: 0 });
  }

  get playing(): boolean {
    return this.#playing;
  }

  /** The getter gives the start of the fade until the next step. A sound that ended keeps it. */
  fadeTo(volume: number, options: FadeOptions): void {
    if (!this.#playing) return;
    const { seconds } = options;
    this.commands.setSoundVolume(this.id, volume, seconds);
    if (seconds === 0) this.#volume = volume;
  }

  stop(options: StopOptions = {}): void {
    if (!this.#playing) return;
    const fadeSeconds = options.fadeSeconds ?? 0;
    this.commands.stopSound(this.id, fadeSeconds);
    if (fadeSeconds === 0) this.#playing = false;
  }
}
