import { registerComponents } from "phi-engine/scene";
import { BodyReporter } from "./BodyReporter";
import { BreakComparisonOnSignal } from "./BreakComparisonOnSignal";
import { CharacterReporter } from "./CharacterReporter";
import { ColliderReporter } from "./ColliderReporter";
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
  BodyReporter,
  BreakComparisonOnSignal,
  CharacterReporter,
  ColliderReporter,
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
