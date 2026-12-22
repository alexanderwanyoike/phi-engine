import type { EngineOutputBus } from './EngineOutputBus';

/** The commands that the audio buses and the playing sounds send. */
export type AudioCommands = Pick<
  EngineOutputBus,
  'setBus' | 'stopBus' | 'setSoundVolume' | 'stopSound'
>;
