import { registerComponents } from 'phi-engine/scene';
import { EarlySave } from './EarlySave';
import { FailedStep } from './FailedStep';
import { ReadJourney } from './ReadJourney';
import { ReadSave } from './ReadSave';
import { SameStep } from './SameStep';
import { SaveLevel } from './SaveLevel';
import { SaveMessages } from './SaveMessages';
import { SaveSlots } from './SaveSlots';
import { WatchState } from './WatchState';

registerComponents({
  EarlySave,
  FailedStep,
  ReadJourney,
  ReadSave,
  SameStep,
  SaveLevel,
  SaveMessages,
  SaveSlots,
  WatchState,
});
