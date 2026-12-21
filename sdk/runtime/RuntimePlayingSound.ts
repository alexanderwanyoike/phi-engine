import type { PlayingSound } from '../audio/PlayingSound';
import type { StopOptions } from '../audio/StopOptions';
import type { AudioCommands } from './AudioCommands';
import type { PlayingSoundWire } from './AudioWire';

export class RuntimePlayingSound implements PlayingSound {
  #playing = true;

  constructor(
    private readonly id: number,
    private readonly commands: AudioCommands,
  ) {}

  /** Takes the state of the step. A sound that is not in the step data ended. */
  sync(state: PlayingSoundWire | undefined): void {
    this.#playing = state?.playing ?? false;
  }

  get playing(): boolean {
    return this.#playing;
  }

  stop(options: StopOptions = {}): void {
    if (!this.#playing) return;
    const fadeSeconds = options.fadeSeconds ?? 0;
    this.commands.stopSound(this.id, fadeSeconds);
    if (fadeSeconds === 0) this.#playing = false;
  }
}
