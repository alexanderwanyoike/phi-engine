import { registerComponents } from 'phi-engine/scene';

import { BadEmitterSpawner } from './effects/bad-emitter-spawner';
import { ErrorProbe } from './effects/error-probe';
import { HitFlash } from './effects/hit-flash';
import { HitSpawner } from './effects/hit-spawner';
import { LateCheckSpawner } from './effects/late-check-spawner';
import { SpawnErrors } from './effects/spawn-errors';
import { CallErrors } from './enemies/call-errors';
import { DashTrail } from './enemies/dash-trail';
import { InkTwin } from './enemies/ink-twin';
import { PlumeBreath } from './enemies/plume-breath';
import { WraithDash } from './enemies/wraith-dash';
import { GateSwitch } from './level/gate-switch';
import { Mover } from './level/mover';
import { RiftGate } from './level/rift-gate';
import { SparkProbe } from './level/spark-probe';
import { SparkSpawner } from './level/spark-spawner';

registerComponents({ BadEmitterSpawner, CallErrors, DashTrail, ErrorProbe, GateSwitch, HitFlash, HitSpawner, InkTwin, LateCheckSpawner, Mover, PlumeBreath, RiftGate, SparkProbe, SparkSpawner, SpawnErrors, WraithDash });
