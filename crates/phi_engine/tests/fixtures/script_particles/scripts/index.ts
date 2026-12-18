import { registerComponents } from 'phi-engine/scene';

import { HitFlash } from './effects/hit-flash';
import { HitSpawner } from './effects/hit-spawner';
import { CallErrors } from './enemies/call-errors';
import { InkTwin } from './enemies/ink-twin';
import { WraithDash } from './enemies/wraith-dash';
import { GateSwitch } from './level/gate-switch';
import { RiftGate } from './level/rift-gate';
import { SparkProbe } from './level/spark-probe';
import { SparkSpawner } from './level/spark-spawner';

registerComponents({ CallErrors, GateSwitch, HitFlash, HitSpawner, InkTwin, RiftGate, SparkProbe, SparkSpawner, WraithDash });
