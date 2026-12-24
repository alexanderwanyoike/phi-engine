import { registerComponents } from 'phi-engine/scene';

import { MoveInOneFrame } from './MoveInOneFrame';
import { ResetBeforeLateRemoval } from './ResetBeforeLateRemoval';
import { ShownPlace } from './ShownPlace';
import { TeleportAndReset } from './TeleportAndReset';
import { WhichBodies } from './WhichBodies';

registerComponents({
  MoveInOneFrame,
  ResetBeforeLateRemoval,
  ShownPlace,
  TeleportAndReset,
  WhichBodies,
});
