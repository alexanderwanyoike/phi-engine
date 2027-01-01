import { registerComponents } from "phi-engine/scene";
import { Body3dReporter } from "./Body3dReporter";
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
import { ParentOnSignal } from "./ParentOnSignal";
import { RecolourAndThrowOnSignal } from "./RecolourAndThrowOnSignal";
import { RecolourOnSignal } from "./RecolourOnSignal";
import { SendTextOnSignal } from "./SendTextOnSignal";
import { SetYToSeven } from "./SetYToSeven";
import { SpawnFollower } from "./SpawnFollower";
import { SpriteAndBiasReporter } from "./SpriteAndBiasReporter";
import { SpriteReporter } from "./SpriteReporter";
import { TargetReporter } from "./TargetReporter";
import { TargetValuesReporter } from "./TargetValuesReporter";
import { ThrowOnSignal } from "./ThrowOnSignal";
import { TreeReporter } from "./TreeReporter";

registerComponents({
  Body3dReporter,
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
  ParentOnSignal,
  RecolourAndThrowOnSignal,
  RecolourOnSignal,
  SendTextOnSignal,
  SetYToSeven,
  SpawnFollower,
  SpriteAndBiasReporter,
  SpriteReporter,
  TargetReporter,
  TargetValuesReporter,
  ThrowOnSignal,
  TreeReporter,
});
