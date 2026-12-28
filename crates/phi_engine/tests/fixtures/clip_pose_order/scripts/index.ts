import { registerComponents } from 'phi-engine/scene';

import { LayerPuncher } from './layer-puncher';
import { PoseProbe } from './pose-probe';
import { Puncher } from './puncher';
import { StepPuncher } from './step-puncher';
import { TipWriter } from './tip-writer';
import { TriggerPlayer } from './trigger-player';

registerComponents({
  LayerPuncher,
  PoseProbe,
  Puncher,
  StepPuncher,
  TipWriter,
  TriggerPlayer,
});
