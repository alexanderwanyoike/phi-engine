import type { SoundPath } from '../assets/SoundPath';
import type { EngineOutputBus } from './EngineOutputBus';
import type { AudioBus } from '../audio/AudioBus';
import type { AudioBusName } from '../audio/AudioBusName';
import type { AudioService } from '../audio/AudioService';
import type { PlayingSound } from '../audio/PlayingSound';
import type { SoundOptions } from '../audio/SoundOptions';
import type { AudioBusWire, AudioWire } from './AudioWire';
import { checkSeconds, checkVolume } from './checkAudioValues';
import { RuntimeAudioBus } from './RuntimeAudioBus';
import { RuntimePlayingSound } from './RuntimePlayingSound';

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

  private volumeValue = 1;

  /** The buses of the last step data, by name. */
  private busStates = new Map<string, AudioBusWire>();

  private readonly buses = new Map<string, RuntimeAudioBus>();

  /** The sounds that play, by script ID, until a step tells that they ended. */
  private readonly sounds = new Map<number, RuntimePlayingSound>();

  /** False until the first step data, so that a call when a module loads does not see no buses. */
  private synced = false;

  attach(output: EngineOutputBus): void {
    this.output = output;
  }

  /** Audio needs the step data and a runtime that runs the game steps. */
  private checkStep(): EngineOutputBus {
    if (!this.output || !this.synced) {
      throw new Error('Use Audio during a game step, such as in onStart().');
    }
    return this.output;
  }

  private get commands(): EngineOutputBus {
    return this.checkStep();
  }

  syncPaths(paths: readonly string[]): void {
    this.soundPaths = new Set(paths);
  }

  /** Takes the audio state of the step, so the getters give it until a set changes a value. */
  sync(audio: AudioWire): void {
    this.synced = true;
    this.volumeValue = audio.volume;
    this.busStates = new Map(audio.buses.map((bus) => [bus.name, bus]));
    for (const [name, bus] of this.buses) {
      const state = this.busStates.get(name);
      if (state) bus.sync(state);
    }
    const sounds = new Map(audio.sounds.map((sound) => [sound.id, sound]));
    for (const [id, sound] of this.sounds) {
      sound.sync(sounds.get(id));
      if (!sound.playing) this.sounds.delete(id);
    }
  }

  get volume(): number {
    this.checkStep();
    return this.volumeValue;
  }

  set volume(volume: number) {
    this.checkStep();
    checkVolume('Audio.volume', volume, 0.8);
    this.commands.setAudioVolume(volume);
    this.volumeValue = volume;
  }

  bus(name: AudioBusName): AudioBus {
    this.checkStep();
    let bus = this.buses.get(name);
    if (!bus) {
      const state = this.busStates.get(name);
      if (!state) throw this.unknownBus('Audio.bus', name);
      bus = new RuntimeAudioBus(name, state, {
        setBus: (change) => this.commands.setBus(change),
        stopBus: (busName, fadeSeconds) => this.stopBus(busName, fadeSeconds),
      });
      this.buses.set(name, bus);
    }
    return bus;
  }

  /** Each bus stops through here, so the records of its sounds know that Rust stops them. */
  private stopBus(bus: string, fadeSeconds: number): void {
    this.commands.stopBus(bus, fadeSeconds);
    for (const sound of this.sounds.values()) {
      if (sound.bus === bus) sound.markStopped(fadeSeconds);
    }
  }

  private unknownBus(call: string, name: unknown): Error {
    const known = [...this.busStates.keys()];
    const buses = known.length ? `The buses are ${known.join(', ')}.` : 'phi.toml has no buses.';
    return new Error(
      `${call} needs a bus of [audio.buses] in phi.toml, such as music. It got ${String(name)}. ${buses}`,
    );
  }

  play(sound: SoundPath, options: SoundOptions = {}): PlayingSound {
    this.checkStep();
    const volume = options.volume ?? 1;
    checkVolume('Audio.play', volume, 0.5);
    checkSoundPath(sound);
    if (this.soundPaths && !this.soundPaths.has(sound)) {
      throw new Error(
        `Audio.play needs a sound file in the project, such as assets/sounds/jump.wav. It got ${String(sound)}.`,
      );
    }
    const bus = options.bus ?? null;
    if (bus !== null && !this.busStates.has(bus)) throw this.unknownBus('Audio.play', bus);
    const fadeInSeconds = options.fadeInSeconds ?? 0;
    checkSeconds('Audio.play', 'a fade-in time', fadeInSeconds, 1);
    const { commands } = this;
    const id = commands.playSound({
      path: sound,
      volume,
      loop: options.loop ?? false,
      bus,
      fade_in_seconds: fadeInSeconds,
    });
    // A fade-in starts from silence.
    const start = fadeInSeconds === 0 ? volume : 0;
    const playing = new RuntimePlayingSound(id, bus, start, commands);
    this.sounds.set(id, playing);
    return playing;
  }
}

export const runtimeAudio = new RuntimeAudio();
