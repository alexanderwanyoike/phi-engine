import { registerComponents } from "phi-engine/scene";
import { PhysicsPoseProbe } from "./PhysicsPoseProbe";

import { ImpulseProbe } from "./ImpulseProbe";

import { MassImpulseProbe } from "./MassImpulseProbe";

import { RejectedPhysicsSpawn } from "./RejectedPhysicsSpawn";

import { PhysicsValidationProbe } from "./PhysicsValidationProbe";

import { ImpulseCancellationProbe } from "./ImpulseCancellationProbe";
import { FrozenPhysicsProbe } from "./FrozenPhysicsProbe";

registerComponents({ ImpulseCancellationProbe, FrozenPhysicsProbe, PhysicsPoseProbe, ImpulseProbe, MassImpulseProbe, RejectedPhysicsSpawn, PhysicsValidationProbe });
