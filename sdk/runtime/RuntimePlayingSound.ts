import type { FadeOptions } from '../audio/FadeOptions';
import type { PlayingSound } from '../audio/PlayingSound';
import type { StopOptions } from '../audio/StopOptions';
import type { AudioCommands } from './AudioCommands';
import type { PlayingSoundWire } from './AudioWire';
import { checkFade, checkStop, checkVolume } from './checkAudioValues';

export class RuntimePlayingSound implements PlayingSound {
  #volume: number;

  #playing = true;

  /** The stop fade has priority over a volume change. */
  #stopping = false;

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
    this.#stopping = state?.stopping ?? false;
    if (state) this.#volume = state.volume;
  }

  get volume(): number {
    return this.#volume;
  }

  set volume(volume: number) {
    checkVolume('PlayingSound.volume', volume, 0.5);
    this.setVolume(volume, 0);
  }

  get playing(): boolean {
    return this.#playing;
  }

  /** The getter gives the start of the fade until the next step. A sound that ended keeps it. */
  fadeTo(volume: number, options: FadeOptions): void {
    this.setVolume(volume, checkFade('PlayingSound.fadeTo', volume, options));
  }

  stop(options?: StopOptions): void {
    const fadeSeconds = checkStop('PlayingSound.stop', options);
    if (!this.#playing) return;
    this.commands.stopSound(this.id, fadeSeconds);
    this.markStopped(fadeSeconds);
  }

  /** Public, because a stop of the bus must also mark this record. */
  markStopped(fadeSeconds: number): void {
    if (fadeSeconds === 0) this.#playing = false;
    else this.#stopping = true;
  }

  private setVolume(volume: number, seconds: number): void {
    if (!this.#playing || this.#stopping) return;
    this.commands.setSoundVolume(this.id, volume, seconds);
    if (seconds === 0) this.#volume = volume;
  }
}
