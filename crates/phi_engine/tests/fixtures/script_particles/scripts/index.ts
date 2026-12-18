import { registerComponents } from 'phi-engine/scene';

import { HitFlash } from './effects/hit-flash';
import { WraithDash } from './enemies/wraith-dash';
import { GateSwitch } from './level/gate-switch';
import { RiftGate } from './level/rift-gate';
import { SparkProbe } from './level/spark-probe';

registerComponents({ GateSwitch, HitFlash, RiftGate, SparkProbe, WraithDash });
