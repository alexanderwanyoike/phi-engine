import { registerComponents } from 'phi-engine/scene';
import { AudioMessages } from './AudioMessages';
import { BadOptions } from './BadOptions';
import { BusFadeBack } from './BusFadeBack';
import { BusGetters } from './BusGetters';
import { BusWatch } from './BusWatch';
import { EarlyAudio } from './EarlyAudio';
import { MusicAtHalf } from './MusicAtHalf';
import { MusicScene } from './MusicScene';
import { SoundGetters } from './SoundGetters';
import { StopDropped } from './StopDropped';
import { StoppingSound } from './StoppingSound';
import { UnknownBus } from './UnknownBus';

registerComponents({
  AudioMessages,
  BadOptions,
  BusFadeBack,
  BusGetters,
  BusWatch,
  EarlyAudio,
  MusicAtHalf,
  MusicScene,
  SoundGetters,
  StopDropped,
  StoppingSound,
  UnknownBus,
});
