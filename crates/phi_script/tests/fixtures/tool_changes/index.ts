import { registerComponents } from "phi-engine/scene";
import { BreakComparisonOnSignal } from "./BreakComparisonOnSignal";
import { Idle } from "./Idle";
import { KeepAtZero } from "./KeepAtZero";
import { RecolourAndThrowOnSignal } from "./RecolourAndThrowOnSignal";
import { RecolourOnSignal } from "./RecolourOnSignal";
import { SetYToSeven } from "./SetYToSeven";
import { SpawnFollower } from "./SpawnFollower";
import { TargetReporter } from "./TargetReporter";
import { ThrowOnSignal } from "./ThrowOnSignal";

registerComponents({
  BreakComparisonOnSignal,
  Idle,
  KeepAtZero,
  RecolourAndThrowOnSignal,
  RecolourOnSignal,
  SetYToSeven,
  SpawnFollower,
  TargetReporter,
  ThrowOnSignal,
});
