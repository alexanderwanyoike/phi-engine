import { registerComponents } from 'phi-engine/scene';
import { AudioMessages } from './AudioMessages';
import { BadOptions } from './BadOptions';
import { BusFadeBack } from './BusFadeBack';
import { BusGetters } from './BusGetters';
import { EarlyAudio } from './EarlyAudio';
import { MusicAtHalf } from './MusicAtHalf';
import { MusicScene } from './MusicScene';
import { SoundGetters } from './SoundGetters';
import { StoppingSound } from './StoppingSound';
import { UnknownBus } from './UnknownBus';

registerComponents({
  AudioMessages,
  BadOptions,
  BusFadeBack,
  BusGetters,
  EarlyAudio,
  MusicAtHalf,
  MusicScene,
  SoundGetters,
  StoppingSound,
  UnknownBus,
});
