import { registerComponents } from "phi-engine/scene";
import { KeepAtZero } from "./KeepAtZero";
import { SetYToSeven } from "./SetYToSeven";
import { SpawnFollower } from "./SpawnFollower";
import { TargetReporter } from "./TargetReporter";
import { ThrowOnSignal } from "./ThrowOnSignal";

registerComponents({ KeepAtZero, SetYToSeven, SpawnFollower, TargetReporter, ThrowOnSignal });
