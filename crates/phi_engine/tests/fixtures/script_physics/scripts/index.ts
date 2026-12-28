import { registerComponents } from "phi-engine/scene";
import { PhysicsPoseProbe } from "./PhysicsPoseProbe";

import { ImpulseAtPoint } from "./ImpulseAtPoint";
import { ImpulseProbe } from "./ImpulseProbe";

import { MassImpulseProbe } from "./MassImpulseProbe";

import { RejectedPhysicsSpawn } from "./RejectedPhysicsSpawn";

import { PhysicsValidationProbe } from "./PhysicsValidationProbe";

import { ImpulseCancellationProbe } from "./ImpulseCancellationProbe";
import { FrozenPhysicsProbe } from "./FrozenPhysicsProbe";
import { TeleportThrowProbe } from "./TeleportThrowProbe";
import { ThrowProbe } from "./ThrowProbe";

registerComponents({ ImpulseCancellationProbe, FrozenPhysicsProbe, PhysicsPoseProbe, ImpulseAtPoint, ImpulseProbe, MassImpulseProbe, RejectedPhysicsSpawn, PhysicsValidationProbe, TeleportThrowProbe, ThrowProbe });

// A valid SDK spawn becomes an invalid raw command to exercise Rust's rejection acknowledgement.
const engine = globalThis as typeof globalThis & { __phiStep?: (payload: string) => string };
const step = engine.__phiStep;
if (step === undefined) throw new Error("The fixture needs the script runtime.");
engine.__phiStep = (payload: string): string => {
  const commands = JSON.parse(step(payload)) as Array<{
    op: string;
    name?: string;
    collider3d?: { layers: string[] };
  }>;
  for (const command of commands) {
    if (command.op === "spawn" && command.name === "Rejected" && command.collider3d) {
      command.collider3d.layers = ["ghost"];
    }
  }
  return JSON.stringify(commands);
};
