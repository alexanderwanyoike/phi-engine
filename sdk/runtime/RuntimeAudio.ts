import type { SoundPath } from '../assets/SoundPath';
import type { EngineOutputBus } from './EngineOutputBus';
import type { AudioBus } from '../audio/AudioBus';
import type { AudioBusName } from '../audio/AudioBusName';
import type { AudioService } from '../audio/AudioService';
import type { PlayingSound } from '../audio/PlayingSound';
import type { SoundOptions } from '../audio/SoundOptions';
import type { AudioCommands } from './AudioCommands';
import type { AudioBusWire, AudioWire } from './AudioWire';
import { RuntimeAudioBus } from './RuntimeAudioBus';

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

  /** The buses of the last step data, by name. */
  private busStates = new Map<string, AudioBusWire>();

  private readonly buses = new Map<string, RuntimeAudioBus>();

  private readonly commands: AudioCommands = {
    setBus: (change) => this.output?.setBus(change),
  };

  attach(output: EngineOutputBus): void {
    this.output = output;
  }

  syncPaths(paths: readonly string[]): void {
    this.soundPaths = new Set(paths);
  }

  /** Takes the audio state of the step, so the getters give it until a set changes a value. */
  sync(audio: AudioWire): void {
    this.busStates = new Map(audio.buses.map((bus) => [bus.name, bus]));
    for (const [name, bus] of this.buses) {
      const state = this.busStates.get(name);
      if (state) bus.sync(state);
    }
  }

  bus(name: AudioBusName): AudioBus {
    let bus = this.buses.get(name);
    if (!bus) {
      const state = this.busStates.get(name);
      if (!state) throw this.unknownBus('Audio.bus', name);
      bus = new RuntimeAudioBus(name, state, this.commands);
      this.buses.set(name, bus);
    }
    return bus;
  }

  private unknownBus(call: string, name: unknown): Error {
    const known = [...this.busStates.keys()];
    const buses = known.length ? `The buses are ${known.join(', ')}.` : 'phi.toml has no buses.';
    return new Error(
      `${call} needs a bus of [audio.buses] in phi.toml, such as music. It got ${String(name)}. ${buses}`,
    );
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
    const bus = options.bus ?? null;
    if (bus !== null && !this.busStates.has(bus)) throw this.unknownBus('Audio.play', bus);
    const { output } = this;
    let id = output?.playSound({ path: sound, volume, loop: options.loop ?? false, bus });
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
