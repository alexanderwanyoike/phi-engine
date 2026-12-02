import { registerComponents } from "phi-engine";
import { ArenaManager } from "./ArenaManager";
import { EnergyShard } from "./EnergyShard";
import { HoverCraftController } from "./HoverCraftController";
import { PatrolSentinel } from "./PatrolSentinel";

registerComponents({
  HoverCraftController,
  EnergyShard,
  PatrolSentinel,
  ArenaManager,
});
