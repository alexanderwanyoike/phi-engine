import { registerComponents } from 'phi-engine/scene';
import { ReadTextScale } from './ReadTextScale';
import { ReadVolumes } from './ReadVolumes';
import { ResetSettings } from './ResetSettings';
import { SaveBetweenSteps } from './SaveBetweenSteps';
import { SaveInFailedStep } from './SaveInFailedStep';
import { SaveTextScale } from './SaveTextScale';
import { SaveVolumes } from './SaveVolumes';
import { WatchTextScale } from './WatchTextScale';

registerComponents({
  ReadTextScale,
  ReadVolumes,
  ResetSettings,
  SaveBetweenSteps,
  SaveInFailedStep,
  SaveTextScale,
  SaveVolumes,
  WatchTextScale,
});
