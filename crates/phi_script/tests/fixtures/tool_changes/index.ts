import { registerComponents } from "phi-engine/scene";
import { BreakComparisonOnSignal } from "./BreakComparisonOnSignal";
import { Idle } from "./Idle";
import { KeepAtZero } from "./KeepAtZero";
import { KeepSpriteWhite } from "./KeepSpriteWhite";
import { LightReporter } from "./LightReporter";
import { MeshReporter } from "./MeshReporter";
import { MoveAndBreakOnSignal } from "./MoveAndBreakOnSignal";
import { RecolourAndThrowOnSignal } from "./RecolourAndThrowOnSignal";
import { RecolourOnSignal } from "./RecolourOnSignal";
import { SetYToSeven } from "./SetYToSeven";
import { SpawnFollower } from "./SpawnFollower";
import { SpriteAndBiasReporter } from "./SpriteAndBiasReporter";
import { SpriteReporter } from "./SpriteReporter";
import { TargetReporter } from "./TargetReporter";
import { ThrowOnSignal } from "./ThrowOnSignal";

registerComponents({
  BreakComparisonOnSignal,
  Idle,
  KeepAtZero,
  KeepSpriteWhite,
  LightReporter,
  MeshReporter,
  MoveAndBreakOnSignal,
  RecolourAndThrowOnSignal,
  RecolourOnSignal,
  SetYToSeven,
  SpawnFollower,
  SpriteAndBiasReporter,
  SpriteReporter,
  TargetReporter,
  ThrowOnSignal,
});
