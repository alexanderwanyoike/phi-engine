import { registerComponents } from 'phi-engine/scene';
import { CancelledImpulses } from './CancelledImpulses';
import { ImpulseBeforeLateRemoval } from './ImpulseBeforeLateRemoval';
import { ImpulseByMass } from './ImpulseByMass';
import { ImpulseErrors } from './ImpulseErrors';
import { PoseReporter } from './PoseReporter';
import { TeleportThrowProbe } from './TeleportThrowProbe';
import { ThrowProbe } from './ThrowProbe';
import { VelocityReporter } from './VelocityReporter';

registerComponents({
  CancelledImpulses,
  ImpulseBeforeLateRemoval,
  ImpulseByMass,
  ImpulseErrors,
  PoseReporter,
  TeleportThrowProbe,
  ThrowProbe,
  VelocityReporter,
});
