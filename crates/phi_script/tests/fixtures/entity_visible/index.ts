import { registerComponents } from "phi-engine/scene";
import { HideAndBreakComparison } from "./HideAndBreakComparison";
import { HideAndThrow } from "./HideAndThrow";
import { HideOnSignal } from "./HideOnSignal";
import { KeepVisible } from "./KeepVisible";
import { PrefabVisibility } from "./PrefabVisibility";
import { ReadVisibleTree } from "./ReadVisibleTree";
import { RefuseWrites } from "./RefuseWrites";
import { SpawnHidden } from "./SpawnHidden";
import { VisibleReporter } from "./VisibleReporter";

registerComponents({
  HideAndBreakComparison,
  HideAndThrow,
  HideOnSignal,
  KeepVisible,
  PrefabVisibility,
  ReadVisibleTree,
  RefuseWrites,
  SpawnHidden,
  VisibleReporter,
});
