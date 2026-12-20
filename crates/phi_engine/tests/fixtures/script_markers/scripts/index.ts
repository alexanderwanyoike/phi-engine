import { registerComponents } from 'phi-engine/scene';

import { Breaker } from './breaker';
import { Chainer } from './chainer';
import { Combo } from './combo';
import { DeferredBreaker } from './deferred-breaker';
import { DeferredKiller } from './deferred-killer';
import { HitWatcher } from './hit-watcher';
import { Killer } from './killer';
import { LateListener } from './late-listener';
import { LayeredStriker } from './layered';
import { Leaver } from './leaver';
import { Mistakes } from './mistakes';
import { Replacer } from './replacer';
import { RootBreaker } from './root-breaker';
import { Striker } from './striker';
import { Watcher } from './watcher';

registerComponents({
  Breaker,
  Chainer,
  Combo,
  DeferredBreaker,
  DeferredKiller,
  HitWatcher,
  Killer,
  LateListener,
  LayeredStriker,
  Leaver,
  Mistakes,
  Replacer,
  RootBreaker,
  Striker,
  Watcher,
});
