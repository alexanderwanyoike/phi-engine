import { registerComponents } from 'phi-engine/scene';
import { ArenaManager } from './ArenaManager';
import { CraftHud } from './CraftHud';
import { EnergyShard } from './EnergyShard';
import { HoverCraftController } from './HoverCraftController';
import { PatrolSentinel } from './PatrolSentinel';

registerComponents({
  HoverCraftController,
  CraftHud,
  EnergyShard,
  PatrolSentinel,
  ArenaManager,
});
