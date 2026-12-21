import type { SoundPath } from '../assets/SoundPath';
import type { EngineOutputBus } from './EngineOutputBus';
import type { AudioService } from '../audio/AudioService';
import type { PlayingSound } from '../audio/PlayingSound';
import type { SoundOptions } from '../audio/SoundOptions';

function checkSoundPath(path: unknown): void {
  const parts = typeof path === 'string' ? path.split('/') : [];
  const file = parts.at(-1)?.toLowerCase() ?? '';
  if (
    parts[0] !== 'assets' ||
    parts.length < 2 ||
    parts.some(
      (part) =>
        !part ||
        part === '.' ||
        part === '..' ||
        ['\\', ':', '#', '\0'].some((character) => part.includes(character)),
    ) ||
    file.length <= 4 ||
    (!file.endsWith('.wav') && !file.endsWith('.ogg'))
  ) {
    throw new Error(
      `Audio.play needs a WAV or Ogg file path in assets/, such as assets/sounds/jump.wav. It got ${String(path)}.`,
    );
  }
}

export class RuntimeAudio implements AudioService {
  private output: EngineOutputBus | null = null;

  private soundPaths: ReadonlySet<string> | null = null;

  attach(output: EngineOutputBus): void {
    this.output = output;
  }

  syncPaths(paths: readonly string[]): void {
    this.soundPaths = new Set(paths);
  }

  play(sound: SoundPath, options: SoundOptions = {}): PlayingSound {
    const volume = options.volume ?? 1;
    if (!Number.isFinite(volume) || volume < 0) {
      throw new RangeError(
        `Audio.play needs a volume of 0 or more, such as 0.5. It got ${volume}.`,
      );
    }
    if (!Number.isFinite(Math.fround(volume))) {
      throw new RangeError(
        `Audio.play needs a volume that fits in a 32-bit float, such as 0.5. It got ${volume}.`,
      );
    }
    checkSoundPath(sound);
    if (this.soundPaths && !this.soundPaths.has(sound)) {
      throw new Error(
        `Audio.play needs a sound file in the project, such as assets/sounds/jump.wav. It got ${String(sound)}.`,
      );
    }
    const { output } = this;
    let id = output?.playSound(sound, volume, options.loop ?? false);
    return {
      stop(): void {
        if (id !== undefined) {
          output?.stopSound(id);
          id = undefined;
        }
      },
    };
  }
}

export const runtimeAudio = new RuntimeAudio();
