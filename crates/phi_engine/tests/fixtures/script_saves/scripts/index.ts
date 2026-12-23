import { registerComponents } from 'phi-engine/scene';
import { EarlySave } from './EarlySave';
import { FailedStep } from './FailedStep';
import { LevelGoal } from './guide/LevelGoal';
import { ProfileList } from './guide/ProfileList';
import { ReadJourney } from './ReadJourney';
import { ReadRecords } from './ReadRecords';
import { ReadSave } from './ReadSave';
import { ReadTwoJourneys } from './ReadTwoJourneys';
import { SameStep } from './SameStep';
import { SaveBetweenSteps } from './SaveBetweenSteps';
import { SaveLevel } from './SaveLevel';
import { SaveMessages } from './SaveMessages';
import { SaveSlots } from './SaveSlots';
import { UpgradeMessages } from './UpgradeMessages';
import { WatchState } from './WatchState';

registerComponents({
  EarlySave,
  FailedStep,
  LevelGoal,
  ProfileList,
  ReadJourney,
  ReadRecords,
  ReadSave,
  ReadTwoJourneys,
  SameStep,
  SaveBetweenSteps,
  SaveLevel,
  SaveMessages,
  SaveSlots,
  UpgradeMessages,
  WatchState,
});
