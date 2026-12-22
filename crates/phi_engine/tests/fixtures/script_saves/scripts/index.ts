import { registerComponents } from 'phi-engine/scene';
import { EarlySave } from './EarlySave';
import { FailedStep } from './FailedStep';
import { ReadSave } from './ReadSave';
import { SameStep } from './SameStep';
import { SaveLevel } from './SaveLevel';
import { SaveSlots } from './SaveSlots';
import { WatchState } from './WatchState';

registerComponents({
  EarlySave,
  FailedStep,
  ReadSave,
  SameStep,
  SaveLevel,
  SaveSlots,
  WatchState,
});
