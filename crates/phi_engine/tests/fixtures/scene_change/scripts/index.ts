import { registerComponents } from 'phi-engine/scene';
import { BackOnDestroy } from './BackOnDestroy';
import { Counted } from './Counted';
import { EndStepFailure } from './EndStepFailure';
import { LootDropper } from './LootDropper';
import { MinionKeeper } from './MinionKeeper';
import { Report } from './Report';
import { SceneSwitch } from './SceneSwitch';
import { Thrower } from './Thrower';

registerComponents({
  BackOnDestroy,
  Counted,
  EndStepFailure,
  LootDropper,
  MinionKeeper,
  Report,
  SceneSwitch,
  Thrower,
});
