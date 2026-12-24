import { registerComponents } from 'phi-engine/scene';
import { CancelledImpulses } from './CancelledImpulses';
import { ImpulseByMass } from './ImpulseByMass';
import { PoseReporter } from './PoseReporter';
import { VelocityReporter } from './VelocityReporter';

registerComponents({ CancelledImpulses, ImpulseByMass, PoseReporter, VelocityReporter });
