import { registerComponents } from 'phi-engine/scene';

import { HitFlash } from './effects/hit-flash';
import { CallErrors } from './enemies/call-errors';
import { WraithDash } from './enemies/wraith-dash';
import { GateSwitch } from './level/gate-switch';
import { RiftGate } from './level/rift-gate';
import { SparkProbe } from './level/spark-probe';

registerComponents({ CallErrors, GateSwitch, HitFlash, RiftGate, SparkProbe, WraithDash });
