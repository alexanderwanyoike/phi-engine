import { registerComponents } from 'phi-engine/scene';
import { ReadTextScale } from './ReadTextScale';
import { SaveBetweenSteps } from './SaveBetweenSteps';
import { SaveInFailedStep } from './SaveInFailedStep';
import { SaveTextScale } from './SaveTextScale';

registerComponents({ ReadTextScale, SaveBetweenSteps, SaveInFailedStep, SaveTextScale });
